// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80296F58 {
            if v_pc < 0x80296740 {
                if v_pc < 0x80296380 {
                    if v_pc < 0x80296194 {
                        if v_pc >= 0x80296040 && v_pc <= 0x80296048 { f_80296040(n); }
                        else                         if v_pc >= 0x80296068 && v_pc <= 0x802960FC { f_80296068(n); }
                        else                         if v_pc >= 0x80296114 && v_pc <= 0x80296114 { f_80296114(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80296194 && v_pc <= 0x80296194 { f_80296194(n); }
                        else                         if v_pc >= 0x80296214 && v_pc <= 0x80296298 { f_80296214(n); }
                        else                         if v_pc >= 0x8029629C && v_pc <= 0x802962F8 { f_8029629c(n); }
                        else                         if v_pc >= 0x802962FC && v_pc <= 0x8029637C { f_802962fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029656C {
                        if v_pc >= 0x80296380 && v_pc <= 0x8029640C { f_80296380(n); }
                        else                         if v_pc >= 0x80296420 && v_pc <= 0x80296484 { f_80296420(n); }
                        else                         if v_pc >= 0x80296488 && v_pc <= 0x80296504 { f_80296488(n); }
                        else                         if v_pc >= 0x80296508 && v_pc <= 0x80296558 { f_80296508(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029656C && v_pc <= 0x8029656C { f_8029656c(n); }
                        else                         if v_pc >= 0x802965EC && v_pc <= 0x802965EC { f_802965ec(n); }
                        else                         if v_pc >= 0x8029666C && v_pc <= 0x802966DC { f_8029666c(n); }
                        else                         if v_pc >= 0x802966E0 && v_pc <= 0x8029673C { f_802966e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80296B30 {
                    if v_pc < 0x802968C4 {
                        if v_pc >= 0x80296740 && v_pc <= 0x802967C0 { f_80296740(n); }
                        else                         if v_pc >= 0x802967C4 && v_pc <= 0x80296840 { f_802967c4(n); }
                        else                         if v_pc >= 0x80296844 && v_pc <= 0x802968C0 { f_80296844(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802968C4 && v_pc <= 0x80296940 { f_802968c4(n); }
                        else                         if v_pc >= 0x80296944 && v_pc <= 0x802969B4 { f_80296944(n); }
                        else                         if v_pc >= 0x802969F0 && v_pc <= 0x80296A54 { f_802969f0(n); }
                        else                         if v_pc >= 0x80296A9C && v_pc <= 0x80296AE4 { f_80296a9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80296D3C {
                        if v_pc >= 0x80296B30 && v_pc <= 0x80296BBC { f_80296b30(n); }
                        else                         if v_pc >= 0x80296BC0 && v_pc <= 0x80296C4C { f_80296bc0(n); }
                        else                         if v_pc >= 0x80296C50 && v_pc <= 0x80296CD8 { f_80296c50(n); }
                        else                         if v_pc >= 0x80296CDC && v_pc <= 0x80296D28 { f_80296cdc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80296D3C && v_pc <= 0x80296DD8 { f_80296d3c(n); }
                        else                         if v_pc >= 0x80296DDC && v_pc <= 0x80296E68 { f_80296ddc(n); }
                        else                         if v_pc >= 0x80296E6C && v_pc <= 0x80296F0C { f_80296e6c(n); }
                        else                         if v_pc >= 0x80296F14 && v_pc <= 0x80296F54 { f_80296f14(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80297764 {
                if v_pc < 0x802972F8 {
                    if v_pc < 0x802970FC {
                        if v_pc >= 0x80296F58 && v_pc <= 0x80296FD4 { f_80296f58(n); }
                        else                         if v_pc >= 0x80296FD8 && v_pc <= 0x8029706C { f_80296fd8(n); }
                        else                         if v_pc >= 0x80297074 && v_pc <= 0x802970F4 { f_80297074(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802970FC && v_pc <= 0x8029714C { f_802970fc(n); }
                        else                         if v_pc >= 0x80297154 && v_pc <= 0x802971BC { f_80297154(n); }
                        else                         if v_pc >= 0x802971C4 && v_pc <= 0x80297254 { f_802971c4(n); }
                        else                         if v_pc >= 0x8029725C && v_pc <= 0x802972F0 { f_8029725c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80297538 {
                        if v_pc >= 0x802972F8 && v_pc <= 0x80297364 { f_802972f8(n); }
                        else                         if v_pc >= 0x8029736C && v_pc <= 0x802973EC { f_8029736c(n); }
                        else                         if v_pc >= 0x802973F0 && v_pc <= 0x80297478 { f_802973f0(n); }
                        else                         if v_pc >= 0x80297498 && v_pc <= 0x80297530 { f_80297498(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80297538 && v_pc <= 0x80297578 { f_80297538(n); }
                        else                         if v_pc >= 0x802975A0 && v_pc <= 0x80297630 { f_802975a0(n); }
                        else                         if v_pc >= 0x8029764C && v_pc <= 0x802976CC { f_8029764c(n); }
                        else                         if v_pc >= 0x802976D4 && v_pc <= 0x80297730 { f_802976d4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80297BA4 {
                    if v_pc < 0x80297950 {
                        if v_pc >= 0x80297764 && v_pc <= 0x802977E8 { f_80297764(n); }
                        else                         if v_pc >= 0x80297804 && v_pc <= 0x802978A0 { f_80297804(n); }
                        else                         if v_pc >= 0x802978AC && v_pc <= 0x80297908 { f_802978ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80297950 && v_pc <= 0x802979E0 { f_80297950(n); }
                        else                         if v_pc >= 0x802979E4 && v_pc <= 0x80297A6C { f_802979e4(n); }
                        else                         if v_pc >= 0x80297A8C && v_pc <= 0x80297AFC { f_80297a8c(n); }
                        else                         if v_pc >= 0x80297B14 && v_pc <= 0x80297B94 { f_80297b14(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80297DCC {
                        if v_pc >= 0x80297BA4 && v_pc <= 0x80297BE8 { f_80297ba4(n); }
                        else                         if v_pc >= 0x80297C04 && v_pc <= 0x80297C94 { f_80297c04(n); }
                        else                         if v_pc >= 0x80297CA0 && v_pc <= 0x80297CA0 { f_80297ca0(n); }
                        else                         if v_pc >= 0x80297D20 && v_pc <= 0x80297DB8 { f_80297d20(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80297DCC && v_pc <= 0x80297E5C { f_80297dcc(n); }
                        else                         if v_pc >= 0x80297E74 && v_pc <= 0x80297F14 { f_80297e74(n); }
                        else                         if v_pc >= 0x80297F24 && v_pc <= 0x80297FB4 { f_80297f24(n); }
                        else                         if v_pc >= 0x80297FC0 && v_pc <= 0x80297FE0 { f_80297fc0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80296040 || nxt > 0x80297FE0 { return; }
    }
}

pub fn f_80296040(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296040 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80296048;
            }
            0x80296048 => {
                cyc += 8;
                n.r[11] = n.r[10] & 0xFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80296068u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029700C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296068(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296068 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x97FFu64;
                n.r[12] = 0xFFFFFFFFFF2C0000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0xFE7Fu64;
                n.r[14] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFFu64;
                cur_pc = 0x802960E8;
            }
            0x802960E8 => {
                cyc += 5;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802960FCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029700C; return;
            }
            0x802960FC => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC30)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[2] as u32);
                n.r[12] = n.r[11] & 0x30u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296558; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296114; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296114(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296114 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3568)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF5100000u64;
                n.r[13] = 0x7080000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x150u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[15] = 0x70B0000u64;
                n.r[15] = n.r[15] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80296194; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296194(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296194 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.r[13] = n.r[13] | 0x1000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x150u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0x70000u64;
                n.cycles = cyc; n.pc = 0x80296214; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296214(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296214 => {
                cyc += 15;
                n.r[11] = n.r[11] | 0xC014u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC30)) as u64;
                n.r[15] = n.r[13] & 0x10u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802963CC; return;
                } else {
                    cur_pc = 0x80296250;
                }
            }
            0x80296250 => {
                cyc += 8;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x4F)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                let b_taken = (n.r[9] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80296278;
                } else {
                    cur_pc = 0x80296270;
                }
            }
            0x80296270 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[9];
                if b_taken {
                    cur_pc = 0x8029627C;
                } else {
                    cur_pc = 0x80296278;
                }
            }
            0x80296278 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8029627C;
            }
            0x8029627C => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xD)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296298;
                } else {
                    cur_pc = 0x80296290;
                }
            }
            0x80296290 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029629C; return;
                } else {
                    cur_pc = 0x80296298;
                }
            }
            0x80296298 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x8029629C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029629c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029629C => {
                cyc += 13;
                n.r[15] = n.r[17] & 0xFFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[14] = n.r[24] | n.r[1];
                n.r[13] = n.r[16] & 0xFFFu64;
                n.r[25] = n.r[13] | n.r[14];
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802962D8;
                } else {
                    cur_pc = 0x802962D0;
                }
            }
            0x802962D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    cur_pc = 0x802962DC;
                } else {
                    cur_pc = 0x802962D8;
                }
            }
            0x802962D8 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802962DC;
            }
            0x802962DC => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802962F8;
                } else {
                    cur_pc = 0x802962F0;
                }
            }
            0x802962F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802962FC; return;
                } else {
                    cur_pc = 0x802962F8;
                }
            }
            0x802962F8 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x802962FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802962fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802962FC => {
                cyc += 20;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = n.r[17] & 0xFFFu64;
                n.r[25] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFFu64;
                n.r[8] = n.r[13] | n.r[25];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 10) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296354;
                } else {
                    cur_pc = 0x8029634C;
                }
            }
            0x8029634C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[8];
                if b_taken {
                    cur_pc = 0x80296358;
                } else {
                    cur_pc = 0x80296354;
                }
            }
            0x80296354 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296358;
            }
            0x80296358 => {
                cyc += 7;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 10) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029637C;
                } else {
                    cur_pc = 0x80296374;
                }
            }
            0x80296374 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296380; return;
                } else {
                    cur_pc = 0x8029637C;
                }
            }
            0x8029637C => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296380; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296380(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296380 => {
                cyc += 20;
                n.r[13] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = n.r[13] & 0xFFFFu64;
                n.r[24] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & 0xFFFFu64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[14] | n.r[8];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB2000000u64;
                n.r[13] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x400u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x802963CC;
            }
            0x802963CC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC30)) as u64;
                n.r[8] = n.r[14] & 0x20u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296558; return;
                } else {
                    cur_pc = 0x802963E0;
                }
            }
            0x802963E0 => {
                cyc += 8;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80296408;
                } else {
                    cur_pc = 0x80296400;
                }
            }
            0x80296400 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[15];
                if b_taken {
                    cur_pc = 0x8029640C;
                } else {
                    cur_pc = 0x80296408;
                }
            }
            0x80296408 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8029640C;
            }
            0x8029640C => {
                cyc += 5;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0xD)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296428; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296420; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296420 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[25];
                if b_taken {
                    cur_pc = 0x8029642C;
                } else {
                    cur_pc = 0x80296428;
                }
            }
            0x80296428 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8029642C;
            }
            0x8029642C => {
                cyc += 12;
                n.r[8] = n.r[17] & 0xFFFu64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[10] = n.r[9] | n.r[1];
                n.r[14] = n.r[16] & 0xFFFu64;
                n.r[11] = n.r[14] | n.r[10];
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296464;
                } else {
                    cur_pc = 0x8029645C;
                }
            }
            0x8029645C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[24];
                if b_taken {
                    cur_pc = 0x80296468;
                } else {
                    cur_pc = 0x80296464;
                }
            }
            0x80296464 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296468;
            }
            0x80296468 => {
                cyc += 5;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296484;
                } else {
                    cur_pc = 0x8029647C;
                }
            }
            0x8029647C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296488; return;
                } else {
                    cur_pc = 0x80296484;
                }
            }
            0x80296484 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296488; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296488(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296488 => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = n.r[17] & 0xFFFu64;
                n.r[10] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[16] & 0xFFFu64;
                n.r[11] = n.r[9] | n.r[10];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 10) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802964DC;
                } else {
                    cur_pc = 0x802964D4;
                }
            }
            0x802964D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[10];
                if b_taken {
                    cur_pc = 0x802964E0;
                } else {
                    cur_pc = 0x802964DC;
                }
            }
            0x802964DC => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802964E0;
            }
            0x802964E0 => {
                cyc += 7;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 10) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296504;
                } else {
                    cur_pc = 0x802964FC;
                }
            }
            0x802964FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296508; return;
                } else {
                    cur_pc = 0x80296504;
                }
            }
            0x80296504 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296508 => {
                cyc += 21;
                n.r[14] = 0x400u64;
                n.r[9] = ((n.r[14] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFFFFu64;
                n.r[25] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0xFFFFu64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[8] | n.r[11];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB2000000u64;
                n.r[9] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x400u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x80296558;
            }
            0x80296558 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC30)) as u64;
                n.r[11] = n.r[8] & 0x2000u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296810; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029656C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029656c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029656C => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3564)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[12] = 0x7080000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[15] = 0x7230000u64;
                n.r[15] = n.r[15] | 0xF156u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802965EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802965ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802965EC => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.r[12] = n.r[12] | 0xC00u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0x50000u64;
                n.cycles = cyc; n.pc = 0x8029666C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029666c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029666C => {
                cyc += 18;
                n.r[8] = n.r[8] | 0xC05Cu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x802966BC;
                } else {
                    cur_pc = 0x802966B4;
                }
            }
            0x802966B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[25];
                if b_taken {
                    cur_pc = 0x802966C0;
                } else {
                    cur_pc = 0x802966BC;
                }
            }
            0x802966BC => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802966C0;
            }
            0x802966C0 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x4A)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802966DC;
                } else {
                    cur_pc = 0x802966D4;
                }
            }
            0x802966D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802966E0; return;
                } else {
                    cur_pc = 0x802966DC;
                }
            }
            0x802966DC => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x802966E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802966e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802966E0 => {
                cyc += 13;
                n.r[11] = n.r[17] & 0xFFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[15] = n.r[12] | n.r[1];
                n.r[8] = n.r[16] & 0xFFFu64;
                n.r[24] = n.r[8] | n.r[15];
                n.w32(n.r[13] as u32, n.r[24] as u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8029671C;
                } else {
                    cur_pc = 0x80296714;
                }
            }
            0x80296714 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[9];
                if b_taken {
                    cur_pc = 0x80296720;
                } else {
                    cur_pc = 0x8029671C;
                }
            }
            0x8029671C => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296720;
            }
            0x80296720 => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x33)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8029673C;
                } else {
                    cur_pc = 0x80296734;
                }
            }
            0x80296734 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296740; return;
                } else {
                    cur_pc = 0x8029673C;
                }
            }
            0x8029673C => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296740(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296740 => {
                cyc += 20;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = n.r[17] & 0xFFFu64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[8] = n.r[16] & 0xFFFu64;
                n.r[13] = n.r[8] | n.r[24];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 10) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296798;
                } else {
                    cur_pc = 0x80296790;
                }
            }
            0x80296790 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    cur_pc = 0x8029679C;
                } else {
                    cur_pc = 0x80296798;
                }
            }
            0x80296798 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8029679C;
            }
            0x8029679C => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x33)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 10) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802967C0;
                } else {
                    cur_pc = 0x802967B8;
                }
            }
            0x802967B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802967C4; return;
                } else {
                    cur_pc = 0x802967C0;
                }
            }
            0x802967C0 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x802967C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802967c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802967C4 => {
                cyc += 20;
                n.r[8] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = n.r[8] & 0xFFFFu64;
                n.r[12] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & 0xFFFFu64;
                n.r[13] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[13];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB2000000u64;
                n.r[8] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x400u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x80296810;
            }
            0x80296810 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[12] = 0xFFFFFFFFFC110000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x9623u64;
                n.r[24] = 0xFFFFFFFFFF2F0000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80296840;
            }
            0x80296840 => {
                cyc += 2;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80296844; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296844(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296844 => {
                cyc += 20;
                n.r[24] = n.r[24] | 0xFFFFu64;
                n.r[14] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x356C)) as i32 as i64 as u64;
                cur_pc = 0x80296890;
            }
            0x80296890 => {
                cyc += 13;
                n.r[13] = 0x7080000u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                cur_pc = 0x802968C0;
            }
            0x802968C0 => {
                cyc += 2;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802968C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802968c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802968C4 => {
                cyc += 20;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = 0x7070000u64;
                n.r[25] = n.r[25] | 0x72ABu64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5700000u64;
                cur_pc = 0x80296910;
            }
            0x80296910 => {
                cyc += 13;
                n.r[13] = n.r[13] | 0x600u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[14] = 0x80000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                cur_pc = 0x80296940;
            }
            0x80296940 => {
                cyc += 2;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80296944; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296944(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296944 => {
                cyc += 20;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0x20000u64;
                n.r[24] = n.r[24] | 0xC024u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x118), 0u32);
                cur_pc = 0x80296990;
            }
            0x80296990 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC30)) as u64;
                n.r[9] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[11] = n.r[25] & n.r[10];
                let b_taken = n.r[11] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x6F), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296D28; return;
                } else {
                    cur_pc = 0x802969B4;
                }
            }
            0x802969B4 => {
                cyc += 15;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[1] = 0x100u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[16] = ((n.r[14] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x200u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802969F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802969f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802969F0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296AE4; return;
                } else {
                    cur_pc = 0x802969F8;
                }
            }
            0x802969F8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296A9C; return;
                } else {
                    cur_pc = 0x80296A00;
                }
            }
            0x80296A00 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x8000u64;
                if b_taken {
                    cur_pc = 0x80296A54;
                } else {
                    cur_pc = 0x80296A08;
                }
            }
            0x80296A08 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B7C; return;
                } else {
                    cur_pc = 0x80296A10;
                }
            }
            0x80296A10 => {
                cyc += 17;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[14] = 0x39u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = 0x1Eu64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | 0xFF00u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x6A), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B80; return;
                } else {
                    cur_pc = 0x80296A54;
                }
            }
            0x80296A54 => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0xFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = 0x34u64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[9] = 0x19u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x6A), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296A9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296a9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296A9C => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0xFFFFFFFFFF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = 0x23u64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[9] = 0x1Bu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x6A), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B80; return;
                } else {
                    cur_pc = 0x80296AE4;
                }
            }
            0x80296AE4 => {
                cyc += 19;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0x50500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x5000u64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[14] = 0x4u64;
                n.r[9] = 0x16u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x6A), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296B80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296B30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296b30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296B30 => {
                cyc += 19;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0x50500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x5000u64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[14] = 0x10u64;
                n.r[9] = 0x16u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x6A), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x80296B80;
                } else {
                    cur_pc = 0x80296B7C;
                }
            }
            0x80296B7C => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x6F), 0u64 as u8);
                cur_pc = 0x80296B80;
            }
            0x80296B80 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296D28; return;
                } else {
                    cur_pc = 0x80296B8C;
                }
            }
            0x80296B8C => {
                cyc += 10;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x6C)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0xB)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                let b_taken = (n.r[13] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80296BBC;
                } else {
                    cur_pc = 0x80296BB4;
                }
            }
            0x80296BB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296BC0; return;
                } else {
                    cur_pc = 0x80296BBC;
                }
            }
            0x80296BBC => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x80296BC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296bc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296BC0 => {
                cyc += 7;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296BE4;
                } else {
                    cur_pc = 0x80296BDC;
                }
            }
            0x80296BDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[11];
                if b_taken {
                    cur_pc = 0x80296BE8;
                } else {
                    cur_pc = 0x80296BE4;
                }
            }
            0x80296BE4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80296BE8;
            }
            0x80296BE8 => {
                cyc += 14;
                n.r[8] = n.r[17] & 0xFFFu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[12] = n.r[16] & 0xFFFu64;
                n.r[13] = n.r[12] | n.r[15];
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x6C)) as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296C28;
                } else {
                    cur_pc = 0x80296C20;
                }
            }
            0x80296C20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    cur_pc = 0x80296C2C;
                } else {
                    cur_pc = 0x80296C28;
                }
            }
            0x80296C28 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296C2C;
            }
            0x80296C2C => {
                cyc += 6;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296C4C;
                } else {
                    cur_pc = 0x80296C44;
                }
            }
            0x80296C44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296C50; return;
                } else {
                    cur_pc = 0x80296C4C;
                }
            }
            0x80296C4C => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296C50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296c50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296C50 => {
                cyc += 21;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r[17] & 0xFFFu64;
                n.r[9] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFFu64;
                n.r[25] = n.r[13] | n.r[9];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x6C)) as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 10) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296CAC;
                } else {
                    cur_pc = 0x80296CA4;
                }
            }
            0x80296CA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[10];
                if b_taken {
                    cur_pc = 0x80296CB0;
                } else {
                    cur_pc = 0x80296CAC;
                }
            }
            0x80296CAC => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296CB0;
            }
            0x80296CB0 => {
                cyc += 8;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 10) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296CD8;
                } else {
                    cur_pc = 0x80296CD0;
                }
            }
            0x80296CD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296CDC; return;
                } else {
                    cur_pc = 0x80296CD8;
                }
            }
            0x80296CD8 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296CDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296cdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296CDC => {
                cyc += 20;
                n.r[25] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r[25] & 0xFFFFu64;
                n.r[13] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0xFFFFu64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = n.r[9] | n.r[11];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB2000000u64;
                n.r[25] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x400u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80296D28;
            }
            0x80296D28 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296990; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296D3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296d3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296D3C => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFDCDC0000u64;
                n.r[1] = n.r[1] | 0xDC00u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r[11] & 0xFFu64;
                n.r[24] = n.r[8] | n.r[1];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC32)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x2E)) as i32 as i64 as u64;
                cur_pc = 0x80296DBC;
            }
            0x80296DBC => {
                cyc += 5;
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                let b_taken = (n.r[8] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80296DD8;
                } else {
                    cur_pc = 0x80296DD0;
                }
            }
            0x80296DD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296DDC; return;
                } else {
                    cur_pc = 0x80296DD8;
                }
            }
            0x80296DD8 => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x80296DDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296ddc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296DDC => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC33)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.r[14] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x31)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296E10;
                } else {
                    cur_pc = 0x80296E08;
                }
            }
            0x80296E08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[13];
                if b_taken {
                    cur_pc = 0x80296E14;
                } else {
                    cur_pc = 0x80296E10;
                }
            }
            0x80296E10 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80296E14;
            }
            0x80296E14 => {
                cyc += 19;
                n.r[9] = n.r[17] & 0xFFFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[8] = n.r[11] | n.r[1];
                n.r[10] = n.r[16] & 0xFFFu64;
                n.r[12] = n.r[10] | n.r[8];
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC32)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x23)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296E68;
                } else {
                    cur_pc = 0x80296E60;
                }
            }
            0x80296E60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296E6C; return;
                } else {
                    cur_pc = 0x80296E68;
                }
            }
            0x80296E68 => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x80296E6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296e6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296E6C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC33)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[24] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80296EA0;
                } else {
                    cur_pc = 0x80296E98;
                }
            }
            0x80296E98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    cur_pc = 0x80296EA4;
                } else {
                    cur_pc = 0x80296EA0;
                }
            }
            0x80296EA0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80296EA4;
            }
            0x80296EA4 => {
                cyc += 26;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r[17] & 0xFFFu64;
                n.r[9] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[16] & 0xFFFu64;
                n.r[11] = n.r[25] | n.r[9];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB3000000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0xC32)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12A)) as i16 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x23)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 10) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296F14; return;
                } else {
                    cur_pc = 0x80296F0C;
                }
            }
            0x80296F0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296F18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296F14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296f14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296F14 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80296F18;
            }
            0x80296F18 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC33)) as i8 as i64 as u64;
                n.r[1] = 0x12u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12E)) as i16 as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[13] = n.lo;
                n.r[15] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 10) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80296F54;
                } else {
                    cur_pc = 0x80296F4C;
                }
            }
            0x80296F4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296F58; return;
                } else {
                    cur_pc = 0x80296F54;
                }
            }
            0x80296F54 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80296F58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296f58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296F58 => {
                cyc += 32;
                n.r[14] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & 0xFFFFu64;
                n.r[10] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFFu64;
                n.r[13] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[12] | n.r[13];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB2000000u64;
                n.r[14] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x400u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1301u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80296FD4;
            }
            0x80296FD4 => {
                cyc += 2;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80296FD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80296fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80296FD8 => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029700C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                cur_pc = 0x80297024;
            }
            0x80297024 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x80297028;
            }
            0x80297028 => {
                cyc += 17;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[14] = n.r[14] | 0x4Fu64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3570)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297074; return;
                } else {
                    cur_pc = 0x8029706C;
                }
            }
            0x8029706C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029707C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297074; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297074(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297074 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x8029707C;
            }
            0x8029707C => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.r[24] = ((n.r[7] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x1FFu64;
                n.r[24] = ((n.r[15] as u32) << 9) as i32 as i64 as u64;
                n.r[25] = n.r[24] | n.r[1];
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x7080000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[4] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFu64;
                n.r[25] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                cur_pc = 0x802970F4;
            }
            0x802970F4 => {
                cyc += 3;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802970FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802970fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802970FC => {
                cyc += 9;
                n.r[24] = n.r[15] & 0xFFFu64;
                n.r[13] = n.r[25] | n.r[1];
                n.r[25] = n.r[13] | n.r[24];
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80297128;
                } else {
                    cur_pc = 0x80297120;
                }
            }
            0x80297120 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x4Fu64;
                if b_taken {
                    cur_pc = 0x80297130;
                } else {
                    cur_pc = 0x80297128;
                }
            }
            0x80297128 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x80297130;
            }
            0x80297130 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029714C;
                } else {
                    cur_pc = 0x80297144;
                }
            }
            0x80297144 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297154; return;
                } else {
                    cur_pc = 0x8029714C;
                }
            }
            0x8029714C => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80297154; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297154(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297154 => {
                cyc += 24;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r[13] & 0xFFFu64;
                n.r[25] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[1] = 0x7000000u64;
                n.r[14] = n.r[25] | n.r[1];
                n.r[13] = n.r[15] | n.r[14];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802971BC;
                } else {
                    cur_pc = 0x802971B4;
                }
            }
            0x802971B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802971C4; return;
                } else {
                    cur_pc = 0x802971BC;
                }
            }
            0x802971BC => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802971C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802971c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802971C4 => {
                cyc += 31;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.r[15] = ((n.r[7] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x1FFu64;
                n.r[15] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.r[14] = n.r[15] | n.r[1];
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[14] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r[14] & 0xFFFu64;
                n.r[24] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r[14] & 0xFFFu64;
                n.r[25] = n.r[24] | n.r[1];
                n.r[24] = n.r[25] | n.r[13];
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8029723C;
            }
            0x8029723C => {
                cyc += 3;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (80i64) { 1 } else { 0 };
                cur_pc = 0x80297244;
            }
            0x80297244 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80297254;
                } else {
                    cur_pc = 0x8029724C;
                }
            }
            0x8029724C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029725C; return;
                } else {
                    cur_pc = 0x80297254;
                }
            }
            0x80297254 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029725C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029725c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029725C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80297278;
                } else {
                    cur_pc = 0x80297270;
                }
            }
            0x80297270 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x4Fu64;
                if b_taken {
                    cur_pc = 0x80297280;
                } else {
                    cur_pc = 0x80297278;
                }
            }
            0x80297278 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x80297280;
            }
            0x80297280 => {
                cyc += 15;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[25] & 0xFFFu64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r[15] & 0xFFFu64;
                n.r[24] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[24];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802972C4;
                } else {
                    cur_pc = 0x802972BC;
                }
            }
            0x802972BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x4Fu64;
                if b_taken {
                    cur_pc = 0x802972CC;
                } else {
                    cur_pc = 0x802972C4;
                }
            }
            0x802972C4 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x802972CC;
            }
            0x802972CC => {
                cyc += 4;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297310; return;
                } else {
                    cur_pc = 0x802972DC;
                }
            }
            0x802972DC => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802972F8; return;
                } else {
                    cur_pc = 0x802972F0;
                }
            }
            0x802972F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297300; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802972F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802972f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802972F8 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x80297300;
            }
            0x80297300 => {
                cyc += 4;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[14];
                if b_taken {
                    cur_pc = 0x80297314;
                } else {
                    cur_pc = 0x80297310;
                }
            }
            0x80297310 => {
                cyc += 2;
                n.r[10] = 0u64;
                cur_pc = 0x80297314;
            }
            0x80297314 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80297330;
                } else {
                    cur_pc = 0x80297328;
                }
            }
            0x80297328 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x4Fu64;
                if b_taken {
                    cur_pc = 0x80297338;
                } else {
                    cur_pc = 0x80297330;
                }
            }
            0x80297330 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x80297338;
            }
            0x80297338 => {
                cyc += 4;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029737C; return;
                } else {
                    cur_pc = 0x80297348;
                }
            }
            0x80297348 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80297364;
                } else {
                    cur_pc = 0x8029735C;
                }
            }
            0x8029735C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029736C; return;
                } else {
                    cur_pc = 0x80297364;
                }
            }
            0x80297364 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029736C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029736c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029736C => {
                cyc += 4;
                n.r[7] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[15];
                if b_taken {
                    cur_pc = 0x80297380;
                } else {
                    cur_pc = 0x8029737C;
                }
            }
            0x8029737C => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x80297380;
            }
            0x80297380 => {
                cyc += 13;
                n.r[13] = n.r[10] & 0xFFFu64;
                n.r[14] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[24] = n.r[14] | n.r[1];
                n.r[25] = n.r[7] & 0xFFFu64;
                n.r[15] = n.r[25] | n.r[24];
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802973C4;
                } else {
                    cur_pc = 0x802973B4;
                }
            }
            0x802973B4 => {
                cyc += 4;
                n.r[8] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[15];
                if b_taken {
                    cur_pc = 0x802973C8;
                } else {
                    cur_pc = 0x802973C4;
                }
            }
            0x802973C4 => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x802973C8;
            }
            0x802973C8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802973EC;
                } else {
                    cur_pc = 0x802973DC;
                }
            }
            0x802973DC => {
                cyc += 4;
                n.r[7] = ((n.r[6] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802973F0; return;
                } else {
                    cur_pc = 0x802973EC;
                }
            }
            0x802973EC => {
                cyc += 2;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x802973F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802973f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802973F0 => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r[8] & 0xFFFu64;
                n.r[24] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[15] = n.r[7] & 0xFFFu64;
                n.r[13] = n.r[15] | n.r[24];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB3000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 10) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80297458;
                } else {
                    cur_pc = 0x80297438;
                }
            }
            0x80297438 => {
                cyc += 8;
                n.r[8] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[13];
                n.r[14] = ((n.r[8] as u32) << 10) as i32 as i64 as u64;
                n.r[8] = n.r[14];
                n.r[25] = ((n.r[8] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[25];
                if b_taken {
                    cur_pc = 0x8029745C;
                } else {
                    cur_pc = 0x80297458;
                }
            }
            0x80297458 => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x8029745C;
            }
            0x8029745C => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 10) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297498; return;
                } else {
                    cur_pc = 0x80297478;
                }
            }
            0x80297478 => {
                cyc += 8;
                n.r[7] = ((n.r[6] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = n.r[24];
                n.r[13] = ((n.r[7] as u32) << 10) as i32 as i64 as u64;
                n.r[7] = n.r[13];
                n.r[14] = ((n.r[7] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029749C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297498; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297498(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297498 => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x8029749C;
            }
            0x8029749C => {
                cyc += 26;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[24] & 0xFFFFu64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[13] | n.r[14];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB2000000u64;
                n.r[14] = 0x4000000u64;
                n.w32(n.r[13] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x400u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297028; return;
                } else {
                    cur_pc = 0x80297504;
                }
            }
            0x80297504 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297024; return;
                } else {
                    cur_pc = 0x80297518;
                }
            }
            0x80297518 => {
                cyc += 3;
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297530 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80297538; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297538(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297538 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80297574;
                } else {
                    cur_pc = 0x80297554;
                }
            }
            0x80297554 => {
                cyc += 3;
                n.r[1] = 0x2000u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80297574;
                } else {
                    cur_pc = 0x80297560;
                }
            }
            0x80297560 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[31] = 0xFFFFFFFF8029756Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029766C; return;
            }
            0x8029756C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x80297578;
                } else {
                    cur_pc = 0x80297574;
                }
            }
            0x80297574 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                cur_pc = 0x80297578;
            }
            0x80297578 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4B80)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = n.r[9] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3538), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297654; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802975A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802975a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802975A0 => {
                cyc += 33;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3549), n.r[10] as u8);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3550), n.r[15] as u16);
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x354E), n.r[24] as u16);
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x354C), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x354A), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3548), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x353C), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x353C)) as i32 as i64 as u64;
                cur_pc = 0x80297620;
            }
            0x80297620 => {
                cyc += 4;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80297630u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x80297630 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x353C)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8029764Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029764c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029764C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029765C;
                } else {
                    cur_pc = 0x80297654;
                }
            }
            0x80297654 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3549), 0u64 as u8);
                cur_pc = 0x8029765C;
            }
            0x8029765C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029766C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                n.w32(n.r[29] as u32, 0u32);
                cur_pc = 0x8029767C;
            }
            0x8029767C => {
                cyc += 7;
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x70C8)) as u64;
                let b_taken = n.r[24] != n.r[4];
                if b_taken {
                    cur_pc = 0x802976A4;
                } else {
                    cur_pc = 0x80297698;
                }
            }
            0x80297698 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x802976B0;
                } else {
                    cur_pc = 0x802976A4;
                }
            }
            0x802976A4 => {
                cyc += 4;
                n.r[8] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[9] as u32);
                cur_pc = 0x802976B0;
            }
            0x802976B0 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802976CC;
                } else {
                    cur_pc = 0x802976BC;
                }
            }
            0x802976BC => {
                cyc += 4;
                n.r[11] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029767C; return; }
                    cur_pc = 0x8029767C;
                } else {
                    cur_pc = 0x802976CC;
                }
            }
            0x802976CC => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802976DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802976D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802976d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802976D4 => {
                cyc += 3;
                n.r[12] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[12] as u8);
                cur_pc = 0x802976DC;
            }
            0x802976DC => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802976E8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3549)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802977E8; return;
                } else {
                    cur_pc = 0x8029770C;
                }
            }
            0x8029770C => {
                cyc += 9;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBC000000u64;
                n.r[8] = n.r[8] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80297730u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3540)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80297730 => {
                cyc += 13;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBC000000u64;
                n.r[12] = n.r[12] | 0x1C06u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF80297764u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x353C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297764(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297764 => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB6000000u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802977BCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3544)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802977BC => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802977E8;
            }
            0x802977E8 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297804(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297804 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3549)) as u64;
                cur_pc = 0x8029780C;
            }
            0x8029780C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297950; return;
                } else {
                    cur_pc = 0x80297824;
                }
            }
            0x80297824 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[25] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297950; return;
                } else {
                    cur_pc = 0x80297848;
                }
            }
            0x80297848 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3548)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802978B4; return;
                } else {
                    cur_pc = 0x80297858;
                }
            }
            0x80297858 => {
                cyc += 18;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x354C)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x354E)) as i16 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[6] = n.r[11];
                n.r[5] = n.r[10];
                n.r[4] = n.r[9];
                n.r[7] = n.r16((n.r[7] as u32).wrapping_sub(0x3550)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802978A0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x802978A0 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (141i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297950; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802978AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802978ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802978AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3548), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297950; return;
                } else {
                    cur_pc = 0x802978B4;
                }
            }
            0x802978B4 => {
                cyc += 18;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x354C)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x354E)) as i16 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[6] = n.r[24];
                n.r[5] = n.r[15];
                n.r[4] = n.r[14];
                n.r[7] = n.r16((n.r[7] as u32).wrapping_sub(0x3550)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802978FCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x802978FC => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297950; return;
                } else {
                    cur_pc = 0x80297908;
                }
            }
            0x80297908 => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x354A)) as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3538)) as u64;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3548), n.r[9] as u8);
                n.r[13] = ((n.r[12] as u32) << (n.r[11] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r[10] | n.r[13];
                n.w8((n.r[1] as u32).wrapping_sub(0x3538), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x10u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80297950; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297950(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297950 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297960 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5D98)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802979B8;
                } else {
                    cur_pc = 0x80297970;
                }
            }
            0x80297970 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0x2000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802979B8;
                } else {
                    cur_pc = 0x80297984;
                }
            }
            0x80297984 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3549)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802979B8;
                } else {
                    cur_pc = 0x80297994;
                }
            }
            0x80297994 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x354A)) as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3538)) as u64;
                n.r[10] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r[8] | n.r[11];
                n.w8((n.r[1] as u32).wrapping_sub(0x3538), n.r[12] as u8);
                cur_pc = 0x802979B8;
            }
            0x802979B8 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3538)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0x4B80), n.r[13] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802979E0 => {
                cyc += 2;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x802979E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802979e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802979E4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x24C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80297A00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80297F74; return;
            }
            0x80297A00 => {
                cyc += 6;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[2] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), 0u64 as u8);
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80297A34;
                } else {
                    cur_pc = 0x80297A18;
                }
            }
            0x80297A18 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80297A20u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.cycles = cyc; n.pc = 0x80297EF8; return;
            }
            0x80297A20 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80297A34;
                } else {
                    cur_pc = 0x80297A28;
                }
            }
            0x80297A28 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[8] as u8);
                cur_pc = 0x80297A34;
            }
            0x80297A34 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80297A50;
                } else {
                    cur_pc = 0x80297A40;
                }
            }
            0x80297A40 => {
                cyc += 4;
                n.r[10] = 0x6u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3530), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297B14; return;
                } else {
                    cur_pc = 0x80297A50;
                }
            }
            0x80297A50 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x354A)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297AFC; return;
                } else {
                    cur_pc = 0x80297A6C;
                }
            }
            0x80297A6C => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0x6u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[14] = n.hi;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80297A8Cu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0xE80)) as u64;
                n.cycles = cyc; n.pc = 0x80297EF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297a8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297A8C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80297AC8;
                } else {
                    cur_pc = 0x80297A94;
                }
            }
            0x80297A94 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0x6u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[24] = n.hi;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xE80)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[25] == n.r[8];
                if b_taken {
                    cur_pc = 0x80297AC8;
                } else {
                    cur_pc = 0x80297ABC;
                }
            }
            0x80297ABC => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80297AD4;
                } else {
                    cur_pc = 0x80297AC8;
                }
            }
            0x80297AC8 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                cur_pc = 0x80297AD4;
            }
            0x80297AD4 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x354A)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80297AFC;
                } else {
                    cur_pc = 0x80297AF0;
                }
            }
            0x80297AF0 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297A6C; return;
                } else {
                    cur_pc = 0x80297AFC;
                }
            }
            0x80297AFC => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0x6u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[25] = n.hi;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3530), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x80297B14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297b14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297B14 => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x44DC), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x24C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                cur_pc = 0x80297B40;
            }
            0x80297B40 => {
                cyc += 16;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3530)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF188)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80297B7C;
            }
            0x80297B7C => {
                cyc += 7;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80297B94;
            }
            0x80297B94 => {
                cyc += 4;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297C78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297BA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297ba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297BA4 => {
                cyc += 17;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = 0x1020u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w16(n.r[11] as u32, n.r[15] as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x3530)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0xA18)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297C04; return;
                } else {
                    cur_pc = 0x80297BE8;
                }
            }
            0x80297BE8 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[12] as u32) as u64;
                n.r[15] = n.r[8] | 0x1u64;
                n.w16(n.r[12] as u32, n.r[15] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80297C04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297C04 => {
                cyc += 26;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = 0x10u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0x10u64;
                n.w16((n.r[25] as u32).wrapping_add(0x6), n.r[24] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = 0x7u64;
                n.w16((n.r[15] as u32).wrapping_add(0x8), n.r[8] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = 0x7u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x14), 0u64 as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x16), 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x18), n.r[24] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x80297C68;
            }
            0x80297C68 => {
                cyc += 4;
                n.w8((n.r[15] as u32).wrapping_add(0x19), n.r[8] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1A), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80297C80;
                } else {
                    cur_pc = 0x80297C78;
                }
            }
            0x80297C78 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[11] as u8);
                cur_pc = 0x80297C80;
            }
            0x80297C80 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297CA0; return;
                } else {
                    cur_pc = 0x80297C94;
                }
            }
            0x80297C94 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297B40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297CA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297ca0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297CA0 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0xC), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = 0x400u64;
                n.r[9] = 0xFFFFFFFFFFFFFFE0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x10), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0x26u64;
                n.r[24] = 0x18u64;
                n.w16(n.r[11] as u32, n.r[12] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w16((n.r[10] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x14), n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1A), 0u64 as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x1A)) as u64;
                n.cycles = cyc; n.pc = 0x80297D20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297D20 => {
                cyc += 16;
                n.w16((n.r[15] as u32).wrapping_add(0x16), n.r[12] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x2D)) as u64;
                n.r[7] = n.r8((n.r[14] as u32).wrapping_add(0x2C)) as u64;
                n.r[6] = n.r8((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[25] = n.r[24] | 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[14] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80297D60u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x80297D60 => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1A), n.r[2] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x10), n.r[15] as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x3530)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0xA18)) as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18), n.r[13] as u16);
                n.r[31] = 0xFFFFFFFF80297DA4u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.cycles = cyc; n.pc = 0x80297EF8; return;
            }
            0x80297DA4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80297DB8;
                } else {
                    cur_pc = 0x80297DAC;
                }
            }
            0x80297DAC => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[25] as u8);
                cur_pc = 0x80297DB8;
            }
            0x80297DB8 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.r[12] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297EBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297DCC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297dcc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297DCC => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297EBC; return;
                } else {
                    cur_pc = 0x80297DD8;
                }
            }
            0x80297DD8 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.r[31] = 0xFFFFFFFF80297E04u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x80297E04 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297E90; return;
                } else {
                    cur_pc = 0x80297E14;
                }
            }
            0x80297E14 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297E90; return;
                } else {
                    cur_pc = 0x80297E20;
                }
            }
            0x80297E20 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[15] as u32) as u64;
                n.r[1] = if (n.r[11] as i64) < (48i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (54i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80297E5C;
                } else {
                    cur_pc = 0x80297E40;
                }
            }
            0x80297E40 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80297E5C;
                } else {
                    cur_pc = 0x80297E48;
                }
            }
            0x80297E48 => {
                cyc += 6;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[13] = 0x1u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[13] as u8);
                cur_pc = 0x80297E5C;
            }
            0x80297E5C => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80297E74u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297e74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297E74 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80297E90;
                } else {
                    cur_pc = 0x80297E84;
                }
            }
            0x80297E84 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297E20; return;
                } else {
                    cur_pc = 0x80297E90;
                }
            }
            0x80297E90 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80297EBC;
                } else {
                    cur_pc = 0x80297EB0;
                }
            }
            0x80297EB0 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297DD8; return;
                } else {
                    cur_pc = 0x80297EBC;
                }
            }
            0x80297EBC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297ECC => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3530)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0xA18)) as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[25] as u32).wrapping_add(0x264), n.r[24] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297EF8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[31] = 0xFFFFFFFF80297F14u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x27)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029766C; return;
            }
            0x80297F14 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[2] as u8);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297F5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80297F24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297f24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297F24 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B80)) as u64;
                n.r[9] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[25] & n.r[10];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80297F5C;
                } else {
                    cur_pc = 0x80297F54;
                }
            }
            0x80297F54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80297F60;
                } else {
                    cur_pc = 0x80297F5C;
                }
            }
            0x80297F5C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80297F60;
            }
            0x80297F60 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r[16] & 0xFFu64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297F74 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = 0x6u64;
                n.w32(n.r[29] as u32, n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80297F84;
            }
            0x80297F84 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B80)) as u64;
                n.r[9] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[25] & n.r[10];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297FC0; return;
                } else {
                    cur_pc = 0x80297FB4;
                }
            }
            0x80297FB4 => {
                cyc += 4;
                n.r[12] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80297FC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80297fc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80297FC0 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80297F84; return;
                } else {
                    cur_pc = 0x80297FD4;
                }
            }
            0x80297FD4 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80297FE0 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFA38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5CC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5D0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5D4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[5] = 0x44u64;
                n.r[31] = 0xFFFFFFFF80298020u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB7B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

