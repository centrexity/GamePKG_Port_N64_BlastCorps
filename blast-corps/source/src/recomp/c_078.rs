// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80282FD0 {
            if v_pc < 0x80282814 {
                if v_pc < 0x80282444 {
                    if v_pc < 0x802821F4 {
                        if v_pc >= 0x8028202C && v_pc <= 0x802820AC { f_8028202c(n); }
                        else                         if v_pc >= 0x802820C0 && v_pc <= 0x802820E4 { f_802820c0(n); }
                        else                         if v_pc >= 0x80282164 && v_pc <= 0x802821D8 { f_80282164(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802821F4 && v_pc <= 0x80282290 { f_802821f4(n); }
                        else                         if v_pc >= 0x8028229C && v_pc <= 0x80282320 { f_8028229c(n); }
                        else                         if v_pc >= 0x80282330 && v_pc <= 0x80282344 { f_80282330(n); }
                        else                         if v_pc >= 0x802823C4 && v_pc <= 0x802823C4 { f_802823c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028261C {
                        if v_pc >= 0x80282444 && v_pc <= 0x80282444 { f_80282444(n); }
                        else                         if v_pc >= 0x802824C4 && v_pc <= 0x80282514 { f_802824c4(n); }
                        else                         if v_pc >= 0x8028251C && v_pc <= 0x80282594 { f_8028251c(n); }
                        else                         if v_pc >= 0x8028259C && v_pc <= 0x80282614 { f_8028259c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028261C && v_pc <= 0x80282694 { f_8028261c(n); }
                        else                         if v_pc >= 0x8028269C && v_pc <= 0x8028271C { f_8028269c(n); }
                        else                         if v_pc >= 0x80282728 && v_pc <= 0x80282784 { f_80282728(n); }
                        else                         if v_pc >= 0x802827B4 && v_pc <= 0x80282804 { f_802827b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80282B84 {
                    if v_pc < 0x80282990 {
                        if v_pc >= 0x80282814 && v_pc <= 0x80282814 { f_80282814(n); }
                        else                         if v_pc >= 0x80282894 && v_pc <= 0x802828EC { f_80282894(n); }
                        else                         if v_pc >= 0x80282900 && v_pc <= 0x80282964 { f_80282900(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80282990 && v_pc <= 0x802829D4 { f_80282990(n); }
                        else                         if v_pc >= 0x802829FC && v_pc <= 0x80282A7C { f_802829fc(n); }
                        else                         if v_pc >= 0x80282A90 && v_pc <= 0x80282AC4 { f_80282a90(n); }
                        else                         if v_pc >= 0x80282AF4 && v_pc <= 0x80282B7C { f_80282af4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80282D9C {
                        if v_pc >= 0x80282B84 && v_pc <= 0x80282BB4 { f_80282b84(n); }
                        else                         if v_pc >= 0x80282C04 && v_pc <= 0x80282C58 { f_80282c04(n); }
                        else                         if v_pc >= 0x80282C80 && v_pc <= 0x80282C80 { f_80282c80(n); }
                        else                         if v_pc >= 0x80282D00 && v_pc <= 0x80282D88 { f_80282d00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80282D9C && v_pc <= 0x80282E10 { f_80282d9c(n); }
                        else                         if v_pc >= 0x80282E48 && v_pc <= 0x80282ED8 { f_80282e48(n); }
                        else                         if v_pc >= 0x80282EEC && v_pc <= 0x80282F38 { f_80282eec(n); }
                        else                         if v_pc >= 0x80282F50 && v_pc <= 0x80282FB8 { f_80282f50(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80283838 {
                if v_pc < 0x80283414 {
                    if v_pc < 0x802831C4 {
                        if v_pc >= 0x80282FD0 && v_pc <= 0x80283060 { f_80282fd0(n); }
                        else                         if v_pc >= 0x80283070 && v_pc <= 0x80283110 { f_80283070(n); }
                        else                         if v_pc >= 0x80283114 && v_pc <= 0x802831B0 { f_80283114(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802831C4 && v_pc <= 0x802831E8 { f_802831c4(n); }
                        else                         if v_pc >= 0x80283268 && v_pc <= 0x80283268 { f_80283268(n); }
                        else                         if v_pc >= 0x802832E8 && v_pc <= 0x80283364 { f_802832e8(n); }
                        else                         if v_pc >= 0x80283394 && v_pc <= 0x802833E4 { f_80283394(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80283620 {
                        if v_pc >= 0x80283414 && v_pc <= 0x80283464 { f_80283414(n); }
                        else                         if v_pc >= 0x80283494 && v_pc <= 0x802834E4 { f_80283494(n); }
                        else                         if v_pc >= 0x80283514 && v_pc <= 0x80283594 { f_80283514(n); }
                        else                         if v_pc >= 0x802835A0 && v_pc <= 0x802835A0 { f_802835a0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80283620 && v_pc <= 0x80283620 { f_80283620(n); }
                        else                         if v_pc >= 0x802836A0 && v_pc <= 0x802836A0 { f_802836a0(n); }
                        else                         if v_pc >= 0x80283720 && v_pc <= 0x802837A8 { f_80283720(n); }
                        else                         if v_pc >= 0x802837BC && v_pc <= 0x80283828 { f_802837bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80283C50 {
                    if v_pc < 0x80283A34 {
                        if v_pc >= 0x80283838 && v_pc <= 0x802838E4 { f_80283838(n); }
                        else                         if v_pc >= 0x802838E8 && v_pc <= 0x8028392C { f_802838e8(n); }
                        else                         if v_pc >= 0x80283934 && v_pc <= 0x80283934 { f_80283934(n); }
                        else                         if v_pc >= 0x802839B4 && v_pc <= 0x802839B4 { f_802839b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80283A34 && v_pc <= 0x80283A34 { f_80283a34(n); }
                        else                         if v_pc >= 0x80283A94 && v_pc <= 0x80283B30 { f_80283a94(n); }
                        else                         if v_pc >= 0x80283B3C && v_pc <= 0x80283B50 { f_80283b3c(n); }
                        else                         if v_pc >= 0x80283BD0 && v_pc <= 0x80283BD0 { f_80283bd0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80283E50 {
                        if v_pc >= 0x80283C50 && v_pc <= 0x80283C50 { f_80283c50(n); }
                        else                         if v_pc >= 0x80283CD0 && v_pc <= 0x80283CD0 { f_80283cd0(n); }
                        else                         if v_pc >= 0x80283D50 && v_pc <= 0x80283D50 { f_80283d50(n); }
                        else                         if v_pc >= 0x80283DD0 && v_pc <= 0x80283DD0 { f_80283dd0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80283E50 && v_pc <= 0x80283E50 { f_80283e50(n); }
                        else                         if v_pc >= 0x80283ED0 && v_pc <= 0x80283ED0 { f_80283ed0(n); }
                        else                         if v_pc >= 0x80283F50 && v_pc <= 0x80283F50 { f_80283f50(n); }
                        else                         if v_pc >= 0x80283FD0 && v_pc <= 0x80283FD0 { f_80283fd0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8028202C || nxt > 0x80283FD0 { return; }
    }
}

pub fn f_8028202c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028202C => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFFF5100000u64;
                n.r[24] = n.r[24] | 0x1000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0x80000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x8028205C;
            }
            0x8028205C => {
                cyc += 21;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0x70000u64;
                n.r[14] = n.r[14] | 0xC07Cu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802820AC;
            }
            0x802820AC => {
                cyc += 5;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028219C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802820C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802820c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802820C0 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C38)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028217C; return;
                } else {
                    cur_pc = 0x802820E4;
                }
            }
            0x802820E4 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0x4300000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[14] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.r[10] = 0x141Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80282164; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282164(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282164 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x8028217C;
            }
            0x8028217C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802820C0; return;
                } else {
                    cur_pc = 0x8028219C;
                }
            }
            0x8028219C => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                n.r[8] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802821C0;
            }
            0x802821C0 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802821D0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x802821D8;
            }
            0x802821D8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xA98u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802821F4u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B34), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802A0B00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802821f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802821F4 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B30), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2E), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80282224 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[16] = n.r[24] ^ 0x7u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8028227C;
                } else {
                    cur_pc = 0x80282254;
                }
            }
            0x80282254 => {
                cyc += 4;
                n.r[16] = n.r[24] ^ 0xBu64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8028227C;
                } else {
                    cur_pc = 0x80282264;
                }
            }
            0x80282264 => {
                cyc += 4;
                n.r[16] = n.r[24] ^ 0x11u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8028227C;
                } else {
                    cur_pc = 0x80282274;
                }
            }
            0x80282274 => {
                cyc += 3;
                n.r[16] = n.r[24] ^ 0x12u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                cur_pc = 0x8028227C;
            }
            0x8028227C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1B2E)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7B), n.r[16] as u8);
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802822C8; return;
                } else {
                    cur_pc = 0x80282290;
                }
            }
            0x80282290 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802822C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028229C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028229c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028229C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x1B30)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B30), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x80282320;
                } else {
                    cur_pc = 0x802822BC;
                }
            }
            0x802822BC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B30), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x80282320;
                } else {
                    cur_pc = 0x802822C8;
                }
            }
            0x802822C8 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802822E4;
                } else {
                    cur_pc = 0x802822D4;
                }
            }
            0x802822D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802822DCu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                n.cycles = cyc; n.pc = 0x8029DBF0; return;
            }
            0x802822DC => {
                cyc += 3;
                n.r[16] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.w8((n.r[29] as u32).wrapping_add(0x7A), n.r[16] as u8);
                cur_pc = 0x802822E4;
            }
            0x802822E4 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80282318;
                } else {
                    cur_pc = 0x802822F0;
                }
            }
            0x802822F0 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x7A)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80282318;
                } else {
                    cur_pc = 0x802822FC;
                }
            }
            0x802822FC => {
                cyc += 7;
                n.r[24] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B30), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2E), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x80282320;
                } else {
                    cur_pc = 0x80282318;
                }
            }
            0x80282318 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B30), 0u64 as u16);
                cur_pc = 0x80282320;
            }
            0x80282320 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1B30)) as i16 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282334; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282330; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282330 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2E), 0u64 as u8);
                cur_pc = 0x80282334;
            }
            0x80282334 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1B2E)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282708; return;
                } else {
                    cur_pc = 0x80282344;
                }
            }
            0x80282344 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0x1030000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = 0x2000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802823C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802823c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802823C4 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.r[24] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x31Du64;
                n.r[8] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x4240u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80282444; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282444(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282444 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0x204u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFC110000u64;
                n.r[10] = n.r[10] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF2F0000u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802824C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802824c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802824C4 => {
                cyc += 18;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1B30)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80282514;
                } else {
                    cur_pc = 0x8028250C;
                }
            }
            0x8028250C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028251C; return;
                } else {
                    cur_pc = 0x80282514;
                }
            }
            0x80282514 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028251C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028251c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028251C => {
                cyc += 31;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r[16] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[11] = n.r[10] | n.r[1];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFD100000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x1B34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.r[14] = 0x70C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x300u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x80282594;
            }
            0x80282594 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.cycles = cyc; n.pc = 0x8028259C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028259c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028259C => {
                cyc += 31;
                n.r[15] = 0x73F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0xF100u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5100000u64;
                n.r[14] = n.r[14] | 0x1000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0xC0000u64;
                n.r[24] = n.r[24] | 0x300u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF2000000u64;
                cur_pc = 0x80282614;
            }
            0x80282614 => {
                cyc += 3;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028261C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028261c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028261C => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = 0x70000u64;
                n.r[12] = n.r[12] | 0xC07Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0x4300000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC568)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x80282694;
            }
            0x80282694 => {
                cyc += 3;
                n.r[15] = 0xA14u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8028269C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028269c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028269C => {
                cyc += 28;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = 0x141Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80282708;
            }
            0x80282708 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                cur_pc = 0x80282714;
            }
            0x80282714 => {
                cyc += 3;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x8028271C;
            }
            0x8028271C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282728(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282728 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B2C), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028273C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282C58; return;
                } else {
                    cur_pc = 0x80282764;
                }
            }
            0x80282764 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x901)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802827B4; return;
                } else {
                    cur_pc = 0x80282774;
                }
            }
            0x80282774 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1B2D)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802827B4; return;
                } else {
                    cur_pc = 0x80282784;
                }
            }
            0x80282784 => {
                cyc += 13;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2D), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x3828));
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE5D8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.fpu_swc1(4, n.r[10] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B2C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802827B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802827b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802827B4 => {
                cyc += 21;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x602u64;
                n.r[11] = 0xC0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                cur_pc = 0x80282804;
            }
            0x80282804 => {
                cyc += 4;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1B2D)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802828EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282814; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282814(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282814 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.r[13] = 0x500000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x4240u64;
                n.r[25] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.r[9] = 0xFFFFFFFFFFFD0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0xF6FBu64;
                n.r[13] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80282894; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282894 => {
                cyc += 23;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = 0x37000000u64;
                n.r[15] = n.r[15] | 0x9Bu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF64F0000u64;
                n.r[9] = n.r[9] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802828EC;
            }
            0x802828EC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1B2D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282B4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282900; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282900(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282900 => {
                cyc += 25;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.fpu_s(3, 16, 8, 10);
                n.fpu_mtc1(10, n.r[15] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(3, 8, 4, 6);
                n.r[5] = n.fpu_mfc1(16);
                n.fpu_w(32, 16, 10);
                n.fpu_s(3, 4, 16, 18);
                n.r[6] = n.fpu_mfc1(8);
                n.r[7] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80282964u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80282964 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x1A28));
                n.r[5] = n.fpu_mfc1(6);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80282990u64;
                n.cycles = cyc; n.pc = 0x802D5A80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282990(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282990 => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE5D8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3820));
                n.fpu_s(33, 10, 8, 0);
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.fpu_d(0, 18, 10, 16);
                n.r[5] = n.r[12];
                n.r[6] = n.r[12];
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.fpu_d(32, 4, 18, 0);
                n.r[31] = 0xFFFFFFFF802829D4u64;
                n.fpu_swc1(4, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802829D4 => {
                cyc += 10;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xE7)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32) << 7) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE4D8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802829FCu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802829fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802829FC => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF000000u64;
                n.r[8] = n.r[8] | 0x64u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0x1020000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE4D8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xE7)) as u64;
                cur_pc = 0x80282A7C;
            }
            0x80282A7C => {
                cyc += 5;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 7) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80282A90u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282a90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282A90 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x1806u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFF38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF80282AC4u64;
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80282AC4 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xA68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80282AF4u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282af4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282AF4 => {
                cyc += 22;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0x2000000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1B2D)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282900; return;
                } else {
                    cur_pc = 0x80282B4C;
                }
            }
            0x80282B4C => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x1B2C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282BB4; return;
                } else {
                    cur_pc = 0x80282B6C;
                }
            }
            0x80282B6C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1B2D)) as u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282BB4; return;
                } else {
                    cur_pc = 0x80282B7C;
                }
            }
            0x80282B7C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282BB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282B84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282b84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282B84 => {
                cyc += 13;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B2C), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x3818));
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1B2D)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x1A28));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B2D), n.r[25] as u8);
                cur_pc = 0x80282BB4;
            }
            0x80282BB4 => {
                cyc += 21;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x602u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80282C04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282C04 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x1B2D)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80282C58;
                } else {
                    cur_pc = 0x80282C30;
                }
            }
            0x80282C30 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE5D8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x3814));
                n.fpu_lwc1(8, n.r[15] as u32);
                n.fpu_s(2, 16, 8, 10);
                n.fpu_s(13, 18, 16, 0);
                n.r[4] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80282C58u64;
                n.cycles = cyc; n.pc = 0x802AC1A0; return;
            }
            0x80282C58 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282c80(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282C80 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[7] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[6] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7670)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[14] as u32);
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7678)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[13] as u32);
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                n.r[8] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.cycles = cyc; n.pc = 0x80282D00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282d00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282D00 => {
                cyc += 16;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[15] as u32);
                n.r[15] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[11] as u32);
                n.r[13] = n.lo;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80282D40u64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x80282D40 => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x130));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x80282D74;
                } else {
                    cur_pc = 0x80282D68;
                }
            }
            0x80282D68 => {
                cyc += 4;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x130));
                cur_pc = 0x80282D74;
            }
            0x80282D74 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282DE8; return;
                } else {
                    cur_pc = 0x80282D88;
                }
            }
            0x80282D88 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282DE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282D9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282d9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282D9C => {
                cyc += 14;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x40F00000u64;
                n.fpu_w(32, 4, 18);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(3, 8, 4, 6);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 18, 10, 16);
                n.fpu_d(13, 4, 18, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80282DD4u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80282DD4 => {
                cyc += 6;
                n.r[12] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.fpu_mtc1(6, n.r[12] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x12C));
                cur_pc = 0x80282DE8;
            }
            0x80282DE8 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282E60; return;
                } else {
                    cur_pc = 0x80282DFC;
                }
            }
            0x80282DFC => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282E60; return;
                } else {
                    cur_pc = 0x80282E10;
                }
            }
            0x80282E10 => {
                cyc += 14;
                n.r[9] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[9] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x40F00000u64;
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(3, 4, 16, 18);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(2, 10, 6, 8);
                n.fpu_d(13, 16, 10, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80282E48u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282e48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282E48 => {
                cyc += 7;
                n.r[14] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x12C));
                cur_pc = 0x80282E60;
            }
            0x80282E60 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80282ED8;
                } else {
                    cur_pc = 0x80282E74;
                }
            }
            0x80282E74 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80282ED8;
                } else {
                    cur_pc = 0x80282E88;
                }
            }
            0x80282E88 => {
                cyc += 14;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x40F00000u64;
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(13, 8, 6, 0);
                n.r[4] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80282EC0u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80282EC0 => {
                cyc += 7;
                n.r[9] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[25] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x12C));
                cur_pc = 0x80282ED8;
            }
            0x80282ED8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282F50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80282EEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282eec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282EEC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80282F50; return;
                } else {
                    cur_pc = 0x80282F00;
                }
            }
            0x80282F00 => {
                cyc += 14;
                n.r[12] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x40F00000u64;
                n.fpu_w(32, 4, 18);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(3, 8, 4, 6);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 18, 10, 16);
                n.fpu_d(13, 4, 18, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80282F38u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80282F38 => {
                cyc += 7;
                n.r[24] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x12C));
                n.cycles = cyc; n.pc = 0x80282F50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282f50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282F50 => {
                cyc += 27;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x12C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3810));
                n.fpu_s(33, 16, 10, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(2, 4, 16, 18);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3808));
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x4452)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3800));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.fpu_d(32, 6, 4, 0);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x12C));
                n.fpu_d(1, 16, 10, 8);
                n.fpu_mtc1(8, n.r[9] as u32);
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_d(1, 4, 16, 18);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x37F8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x80282FB8;
            }
            0x80282FB8 => {
                cyc += 7;
                n.fpu_w(33, 16, 8);
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_d(2, 4, 16, 18);
                n.cycles = cyc; n.pc = 0x80282FD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80282fd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80282FD0 => {
                cyc += 17;
                n.fpu_s(33, 10, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x12C));
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x37F0));
                n.r[13] = n.lo;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 8, 4, 6);
                n.multu(n.r[24] as u32, n.r[10] as u32);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x37E8));
                n.r[9] = n.lo;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_d(1, 18, 8, 16);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_d(0, 4, 10, 18);
                n.fpu_w(32, 12, 8);
                n.fpu_d(32, 6, 4, 0);
                n.r[31] = 0xFFFFFFFF80283014u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x12C));
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x80283014 => {
                cyc += 8;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x37E0));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x130));
                n.fpu_s(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80283044;
                } else {
                    cur_pc = 0x80283034;
                }
            }
            0x80283034 => {
                cyc += 4;
                n.r[14] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x12A), n.r[14] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x12B), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802830E8; return;
                } else {
                    cur_pc = 0x80283044;
                }
            }
            0x80283044 => {
                cyc += 7;
                n.r[1] = 0x43FA0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x130));
                n.fpu_s(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283070; return;
                } else {
                    cur_pc = 0x80283060;
                }
            }
            0x80283060 => {
                cyc += 4;
                n.r[11] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x12B), n.r[11] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x12A), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802830E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80283070; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283070(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283070 => {
                cyc += 18;
                n.r[1] = 0x43FA0000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x130));
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(1, 16, 6, 8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x37DC));
                n.fpu_s(3, 18, 16, 10);
                n.fpu_s(2, 6, 18, 4);
                n.fpu_s(13, 8, 6, 0);
                n.r[12] = n.fpu_mfc1(8);
                n.r[8] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x128), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x802830D0;
                } else {
                    cur_pc = 0x802830B8;
                }
            }
            0x802830B8 => {
                cyc += 6;
                n.r[10] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[9] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x12B), n.r[9] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x12A), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x802830E8;
                } else {
                    cur_pc = 0x802830D0;
                }
            }
            0x802830D0 => {
                cyc += 7;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x128)) as i16 as i64 as u64;
                n.r[11] = 0x1FEu64;
                n.r[25] = 0xFFu64;
                n.r[15] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x12B), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x12A), n.r[25] as u8);
                cur_pc = 0x802830E8;
            }
            0x802830E8 => {
                cyc += 7;
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x130));
                n.fpu_s(60, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80283110;
                } else {
                    cur_pc = 0x80283104;
                }
            }
            0x80283104 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x9F), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283114; return;
                } else {
                    cur_pc = 0x80283110;
                }
            }
            0x80283110 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x9F), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80283114; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283114(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283114 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x1Eu64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[1] = if n.r[12] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80283140;
                } else {
                    cur_pc = 0x80283134;
                }
            }
            0x80283134 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283750; return;
                } else {
                    cur_pc = 0x80283140;
                }
            }
            0x80283140 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7660)) as i32 as i64 as u64;
                n.r[1] = 0x980000u64;
                n.r[1] = n.r[1] | 0x967Fu64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283750; return;
                } else {
                    cur_pc = 0x80283158;
                }
            }
            0x80283158 => {
                cyc += 7;
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[5] = 0x41A00000u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80283174u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80283174 => {
                cyc += 10;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x12C));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(7, 6, 4, 0);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(6);
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8028319Cu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8028319C => {
                cyc += 5;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF802831B0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802831B0 => {
                cyc += 5;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFFC3160000u64;
                n.r[6] = 0xFFFFFFFFC3660000u64;
                n.r[31] = 0xFFFFFFFF802831C4u64;
                n.r[7] = 0xFFFFFFFFC4480000u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802831c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802831C4 => {
                cyc += 5;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF802831D8u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802831D8 => {
                cyc += 4;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802831E8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1580)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802831E8 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = 0x1030000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = 0x2000000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB4000000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7F84)) as u64;
                n.r[12] = 0x1020000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283268; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283268(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283268 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1580)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = 0x60000u64;
                n.r[11] = n.r[11] | 0x1204u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0x1402u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802832E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802832e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802832E8 => {
                cyc += 18;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80283364;
                } else {
                    cur_pc = 0x80283330;
                }
            }
            0x80283330 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0x550000u64;
                n.r[13] = n.r[13] | 0x2008u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283394; return;
                } else {
                    cur_pc = 0x80283364;
                }
            }
            0x80283364 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = 0x500000u64;
                n.r[8] = n.r[8] | 0x41C8u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80283394; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283394 => {
                cyc += 21;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFC110000u64;
                n.r[13] = n.r[13] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF2F0000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                cur_pc = 0x802833E4;
            }
            0x802833E4 => {
                cyc += 13;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x12B)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x12A)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[10] = n.r[12] & 0xFFu64;
                n.r[25] = n.r[9] & 0xFFu64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 24) as i32 as i64 as u64;
                n.r[14] = n.r[13] | n.r[11];
                n.r[8] = n.r[15] & 0xFFu64;
                n.r[24] = n.r[14] | n.r[8];
                n.cycles = cyc; n.pc = 0x80283414; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283414(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283414 => {
                cyc += 21;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.r[25] = n.r[25] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = 0x7C00000u64;
                n.r[11] = n.r[11] | 0x7C0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                cur_pc = 0x80283464;
            }
            0x80283464 => {
                cyc += 13;
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCEB0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF5100000u64;
                n.r[8] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80283494; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283494(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283494 => {
                cyc += 21;
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                n.r[24] = 0x73F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0xF100u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD9B8)) as i32 as i64 as u64;
                cur_pc = 0x802834E4;
            }
            0x802834E4 => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[8] = n.r[8] | 0x1000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.cycles = cyc; n.pc = 0x80283514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283514 => {
                cyc += 21;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = 0x70000u64;
                n.r[15] = n.r[15] | 0xC07Cu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0x4900000u64;
                cur_pc = 0x80283564;
            }
            0x80283564 => {
                cyc += 13;
                n.r[12] = n.r[12] | 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80283594;
            }
            0x80283594 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802835A0u64;
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802835a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802835A0 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[14] = 0xA14u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = 0x141Eu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0x1E0000u64;
                n.r[24] = n.r[24] | 0xA00u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80283620; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283620(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283620 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = 0xA0000u64;
                n.r[11] = n.r[11] | 0x2814u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0x280000u64;
                n.r[10] = n.r[10] | 0x3214u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x320000u64;
                n.r[14] = n.r[14] | 0x1E14u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802836A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802836a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802836A0 => {
                cyc += 33;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0x3C0000u64;
                n.r[25] = n.r[25] | 0x4650u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = 0x5A0000u64;
                n.r[24] = n.r[24] | 0x3C50u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = 0x460000u64;
                n.r[11] = n.r[11] | 0x5A50u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283720(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283720 => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80283750;
            }
            0x80283750 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028376C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFDE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x220), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x220)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x224), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x228), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x22C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x22C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x238)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x234)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802837A8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x802837A8 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x218), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x218)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (22000i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802837CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802837BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802837bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802837BC => {
                cyc += 5;
                n.r[25] = 0xAu64;
                n.r[8] = 0x4B0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x217), n.r[25] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x210), n.r[8] as u32);
                cur_pc = 0x802837CC;
            }
            0x802837CC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x218)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (22000i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xABE0u64;
                if b_taken {
                    cur_pc = 0x802837F4;
                } else {
                    cur_pc = 0x802837DC;
                }
            }
            0x802837DC => {
                cyc += 3;
                n.r[1] = if (n.r[9] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802837F4;
                } else {
                    cur_pc = 0x802837E8;
                }
            }
            0x802837E8 => {
                cyc += 4;
                n.r[10] = 0x960u64;
                n.w8((n.r[29] as u32).wrapping_add(0x217), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x210), n.r[10] as u32);
                cur_pc = 0x802837F4;
            }
            0x802837F4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x218)) as i32 as i64 as u64;
                n.r[1] = 0xABE0u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80283818;
                } else {
                    cur_pc = 0x80283808;
                }
            }
            0x80283808 => {
                cyc += 5;
                n.r[12] = 0xFu64;
                n.r[13] = 0x12C0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x217), n.r[12] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x210), n.r[13] as u32);
                cur_pc = 0x80283818;
            }
            0x80283818 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283838; return;
                } else {
                    cur_pc = 0x80283828;
                }
            }
            0x80283828 => {
                cyc += 5;
                n.r[15] = 0xAu64;
                n.r[24] = 0x4B0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x217), n.r[15] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x210), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80283838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283838 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x37D8));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(1, 10, 6, 8);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x37D0));
                n.fpu_mtc1(6, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                n.fpu_d(1, 18, 16, 10);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(32, 4, 18, 0);
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80283880u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80283880 => {
                cyc += 25;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x22C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x234)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x210)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.div(n.r[9] as i32, n.r[10] as i32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x238)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[10] as i32);
                n.r[15] = n.lo;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 8, 8);
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.fpu_w(32, 16, 16);
                n.r[5] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802838E8; return;
                } else {
                    cur_pc = 0x802838E4;
                }
            }
            0x802838E4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802838E4); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802838e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802838E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80283900;
                } else {
                    cur_pc = 0x802838F4;
                }
            }
            0x802838F4 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80283900;
                } else {
                    cur_pc = 0x802838FC;
                }
            }
            0x802838FC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802838FC); return;
            }
            0x80283900 => {
                cyc += 4;
                n.r[7] = n.fpu_mfc1(16);
                n.r[6] = 0x0u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80283914;
                } else {
                    cur_pc = 0x80283910;
                }
            }
            0x80283910 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283910); return;
            }
            0x80283914 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8028392C;
                } else {
                    cur_pc = 0x80283920;
                }
            }
            0x80283920 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028392C;
                } else {
                    cur_pc = 0x80283928;
                }
            }
            0x80283928 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283928); return;
            }
            0x8028392C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80283934u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283934(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283934 => {
                cyc += 33;
                n.r[1] = 0x42680000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x144));
                n.r[1] = 0x43430000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x13C));
                n.fpu_s(0, 4, 10, 18);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.fpu_s(0, 10, 8, 16);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 18, 10, 0);
                n.r[11] = n.fpu_mfc1(6);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(18);
                n.r[14] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20C), n.r[13] as u16);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x20C)) as i16 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27D0), n.r[15] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20E), n.r[11] as u16);
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x20E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x802839B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802839b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802839B4 => {
                cyc += 33;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27CE), n.r[9] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x20C)) as i16 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27C0), n.r[14] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x20E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27BE), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x20C)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27B0), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80283A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283a34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283A34 => {
                cyc += 24;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x20E)) as i16 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27AE), n.r[24] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x20C)) as i16 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27A0), n.r[12] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80283A94u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x279E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802C1B9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283a94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283A94 => {
                cyc += 27;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7670)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x22C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x210)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[9] as i32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7678)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[9] as i32);
                n.r[10] = n.lo;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 4, 4);
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80283B04;
                } else {
                    cur_pc = 0x80283B00;
                }
            }
            0x80283B00 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283B00); return;
            }
            0x80283B04 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80283B1C;
                } else {
                    cur_pc = 0x80283B10;
                }
            }
            0x80283B10 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80283B1C;
                } else {
                    cur_pc = 0x80283B18;
                }
            }
            0x80283B18 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283B18); return;
            }
            0x80283B1C => {
                cyc += 4;
                n.r[7] = n.fpu_mfc1(6);
                n.r[6] = 0x0u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80283B30;
                } else {
                    cur_pc = 0x80283B2C;
                }
            }
            0x80283B2C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283B2C); return;
            }
            0x80283B30 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80283B48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80283B3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283b3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283B3C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80283B48;
                } else {
                    cur_pc = 0x80283B44;
                }
            }
            0x80283B44 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80283B44); return;
            }
            0x80283B48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80283B50u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x80283B50 => {
                cyc += 33;
                n.r[1] = 0x42680000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x144));
                n.r[1] = 0x43430000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x13C));
                n.fpu_s(0, 10, 8, 16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.fpu_s(0, 8, 4, 6);
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 10, 0);
                n.r[24] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 16, 8, 0);
                n.r[12] = n.fpu_mfc1(18);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(16);
                n.r[14] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x208), n.r[13] as u16);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x208)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2790), n.r[10] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20A), n.r[12] as u16);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x20A)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x80283BD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283bd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283BD0 => {
                cyc += 33;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x278E), n.r[25] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x208)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2780), n.r[14] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x20A)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x277E), n.r[24] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x208)) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2770), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80283C50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283c50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283C50 => {
                cyc += 33;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x20A)) as i16 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x276E), n.r[15] as u16);
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x208)) as i16 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2760), n.r[11] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x275E), n.r[9] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.r[24] = n.r[24] | 0x40u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283CD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283cd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283CD0 => {
                cyc += 33;
                n.r[11] = 0x2000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = 0x1020000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB6000000u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.r[11] = 0x204u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.cycles = cyc; n.pc = 0x80283D50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283d50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283D50 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0x1001u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283DD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283dd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283DD0 => {
                cyc += 33;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = 0x7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[11] = 0x7070000u64;
                n.r[11] = n.r[11] | 0xF400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80283E50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283e50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283E50 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC6B0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF5700000u64;
                n.r[15] = n.r[15] | 0x100u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[24] = 0x7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80283ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283ed0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283ED0 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0x73F0000u64;
                n.r[25] = n.r[25] | 0xF200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5680000u64;
                n.r[14] = n.r[14] | 0x400u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283F50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283f50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283F50 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[10] = 0x50000u64;
                n.r[10] = n.r[10] | 0x140u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.r[25] = n.r[25] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[12] = 0x30000u64;
                n.r[12] = n.r[12] | 0xE03Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5600000u64;
                n.r[10] = n.r[10] | 0x900u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80283FD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80283fd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80283FD0 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x217)) as u64;
                n.r[1] = 0x1050000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                n.r[24] = n.r[8] & 0xFu64;
                n.r[25] = ((n.r[24] as u32) << 10) as i32 as i64 as u64;
                n.r[11] = n.r[25] | n.r[1];
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = n.r[11] | 0x100u64;
                n.r[13] = n.r[12] | 0x60u64;
                n.r[14] = n.r[13] | n.r[24];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.r[8] = n.r[8] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[11] = 0x10F0000u64;
                n.r[11] = n.r[11] | 0xC0FCu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80284050; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

