// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802D50E0 {
            if v_pc < 0x802D48B4 {
                if v_pc < 0x802D446C {
                    if v_pc < 0x802D41F8 {
                        if v_pc >= 0x802D4020 && v_pc <= 0x802D40AC { f_802d4020(n); }
                        else                         if v_pc >= 0x802D40C4 && v_pc <= 0x802D40CC { f_802d40c4(n); }
                        else                         if v_pc >= 0x802D414C && v_pc <= 0x802D41DC { f_802d414c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D41F8 && v_pc <= 0x802D427C { f_802d41f8(n); }
                        else                         if v_pc >= 0x802D42B0 && v_pc <= 0x802D42B0 { f_802d42b0(n); }
                        else                         if v_pc >= 0x802D4330 && v_pc <= 0x802D43B0 { f_802d4330(n); }
                        else                         if v_pc >= 0x802D43B8 && v_pc <= 0x802D445C { f_802d43b8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D461C {
                        if v_pc >= 0x802D446C && v_pc <= 0x802D44FC { f_802d446c(n); }
                        else                         if v_pc >= 0x802D4520 && v_pc <= 0x802D45BC { f_802d4520(n); }
                        else                         if v_pc >= 0x802D45C4 && v_pc <= 0x802D4614 { f_802d45c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D461C && v_pc <= 0x802D46C0 { f_802d461c(n); }
                        else                         if v_pc >= 0x802D46CC && v_pc <= 0x802D475C { f_802d46cc(n); }
                        else                         if v_pc >= 0x802D476C && v_pc <= 0x802D4800 { f_802d476c(n); }
                        else                         if v_pc >= 0x802D4810 && v_pc <= 0x802D48B0 { f_802d4810(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D4CE8 {
                    if v_pc < 0x802D4A8C {
                        if v_pc >= 0x802D48B4 && v_pc <= 0x802D4950 { f_802d48b4(n); }
                        else                         if v_pc >= 0x802D4958 && v_pc <= 0x802D49F0 { f_802d4958(n); }
                        else                         if v_pc >= 0x802D49F4 && v_pc <= 0x802D4A74 { f_802d49f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D4A8C && v_pc <= 0x802D4AD8 { f_802d4a8c(n); }
                        else                         if v_pc >= 0x802D4B10 && v_pc <= 0x802D4BA4 { f_802d4b10(n); }
                        else                         if v_pc >= 0x802D4BB8 && v_pc <= 0x802D4C48 { f_802d4bb8(n); }
                        else                         if v_pc >= 0x802D4C5C && v_pc <= 0x802D4CB8 { f_802d4c5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D4ECC {
                        if v_pc >= 0x802D4CE8 && v_pc <= 0x802D4D84 { f_802d4ce8(n); }
                        else                         if v_pc >= 0x802D4D90 && v_pc <= 0x802D4E20 { f_802d4d90(n); }
                        else                         if v_pc >= 0x802D4E40 && v_pc <= 0x802D4EB8 { f_802d4e40(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D4ECC && v_pc <= 0x802D4F3C { f_802d4ecc(n); }
                        else                         if v_pc >= 0x802D4F68 && v_pc <= 0x802D4FC0 { f_802d4f68(n); }
                        else                         if v_pc >= 0x802D4FDC && v_pc <= 0x802D4FDC { f_802d4fdc(n); }
                        else                         if v_pc >= 0x802D505C && v_pc <= 0x802D50A4 { f_802d505c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802D58B4 {
                if v_pc < 0x802D54C0 {
                    if v_pc < 0x802D5268 {
                        if v_pc >= 0x802D50E0 && v_pc <= 0x802D516C { f_802d50e0(n); }
                        else                         if v_pc >= 0x802D5180 && v_pc <= 0x802D51CC { f_802d5180(n); }
                        else                         if v_pc >= 0x802D51D8 && v_pc <= 0x802D5258 { f_802d51d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D5268 && v_pc <= 0x802D52F8 { f_802d5268(n); }
                        else                         if v_pc >= 0x802D52FC && v_pc <= 0x802D539C { f_802d52fc(n); }
                        else                         if v_pc >= 0x802D53A0 && v_pc <= 0x802D5410 { f_802d53a0(n); }
                        else                         if v_pc >= 0x802D544C && v_pc <= 0x802D5470 { f_802d544c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D5680 {
                        if v_pc >= 0x802D54C0 && v_pc <= 0x802D54C0 { f_802d54c0(n); }
                        else                         if v_pc >= 0x802D5540 && v_pc <= 0x802D55D8 { f_802d5540(n); }
                        else                         if v_pc >= 0x802D55E4 && v_pc <= 0x802D5600 { f_802d55e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D5680 && v_pc <= 0x802D56E8 { f_802d5680(n); }
                        else                         if v_pc >= 0x802D56EC && v_pc <= 0x802D5760 { f_802d56ec(n); }
                        else                         if v_pc >= 0x802D5764 && v_pc <= 0x802D5800 { f_802d5764(n); }
                        else                         if v_pc >= 0x802D5810 && v_pc <= 0x802D5854 { f_802d5810(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D5C18 {
                    if v_pc < 0x802D59F8 {
                        if v_pc >= 0x802D58B4 && v_pc <= 0x802D5950 { f_802d58b4(n); }
                        else                         if v_pc >= 0x802D5958 && v_pc <= 0x802D5998 { f_802d5958(n); }
                        else                         if v_pc >= 0x802D59AC && v_pc <= 0x802D59F0 { f_802d59ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D59F8 && v_pc <= 0x802D5A80 { f_802d59f8(n); }
                        else                         if v_pc >= 0x802D5A9C && v_pc <= 0x802D5B0C { f_802d5a9c(n); }
                        else                         if v_pc >= 0x802D5B20 && v_pc <= 0x802D5B54 { f_802d5b20(n); }
                        else                         if v_pc >= 0x802D5B94 && v_pc <= 0x802D5B94 { f_802d5b94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D5E34 {
                        if v_pc >= 0x802D5C18 && v_pc <= 0x802D5C98 { f_802d5c18(n); }
                        else                         if v_pc >= 0x802D5CA4 && v_pc <= 0x802D5D24 { f_802d5ca4(n); }
                        else                         if v_pc >= 0x802D5D4C && v_pc <= 0x802D5DC0 { f_802d5d4c(n); }
                        else                         if v_pc >= 0x802D5DC4 && v_pc <= 0x802D5E30 { f_802d5dc4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D5E34 && v_pc <= 0x802D5EB0 { f_802d5e34(n); }
                        else                         if v_pc >= 0x802D5EB4 && v_pc <= 0x802D5F30 { f_802d5eb4(n); }
                        else                         if v_pc >= 0x802D5F34 && v_pc <= 0x802D5FE0 { f_802d5f34(n); }
                        else                         if v_pc >= 0x802D5FF0 && v_pc <= 0x802D5FF0 { f_802d5ff0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802D4020 || nxt > 0x802D5FF0 { return; }
    }
}

pub fn f_802d4020(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4020 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[31] = 0xFFFFFFFF802D4040u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3280), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802DB9A0; return;
            }
            0x802D4040 => {
                cyc += 4;
                n.r[16] = n.r[2];
                n.r[1] = 0x20000000u64;
                n.r[31] = 0xFFFFFFFF802D4050u64;
                n.r[4] = n.r[16] | n.r[1];
                n.cycles = cyc; n.pc = 0x802DB990; return;
            }
            0x802D4050 => {
                cyc += 3;
                n.r[4] = 0x1000000u64;
                n.r[31] = 0xFFFFFFFF802D405Cu64;
                n.r[4] = n.r[4] | 0x800u64;
                n.cycles = cyc; n.pc = 0x802DB9B0; return;
            }
            0x802D405C => {
                cyc += 4;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[31] = 0xFFFFFFFF802D406Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB9C0; return;
            }
            0x802D406C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D408C;
                } else {
                    cur_pc = 0x802D4074;
                }
            }
            0x802D4074 => {
                cyc += 4;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[31] = 0xFFFFFFFF802D4084u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB9C0; return;
            }
            0x802D4084 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D4074; return; }
                    cur_pc = 0x802D4074;
                } else {
                    cur_pc = 0x802D408C;
                }
            }
            0x802D408C => {
                cyc += 6;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[15] = n.r[5] | 0x8u64;
                n.r[31] = 0xFFFFFFFF802D40A4u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x802DBA10; return;
            }
            0x802D40A4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D40CC; return;
                } else {
                    cur_pc = 0x802D40AC;
                }
            }
            0x802D40AC => {
                cyc += 6;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[24] = n.r[5] | 0x8u64;
                n.r[31] = 0xFFFFFFFF802D40C4u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802DBA10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d40c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D40C4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D40AC; return;
                } else {
                    cur_pc = 0x802D40CC;
                }
            }
            0x802D40CC => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF802E0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBA60)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80000000u64;
                n.r[13] = 0xFFFFFFFF802E0000u64;
                n.w32(n.r[25] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFBA60)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[1] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x80u64;
                n.r[9] = 0xFFFFFFFF802E0000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBA60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[1] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x100u64;
                n.r[14] = 0xFFFFFFFF802E0000u64;
                n.w32(n.r[12] as u32, n.r[1] as u32);
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBA60)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[1] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x180u64;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x802D414C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d414c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D414C => {
                cyc += 18;
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[1] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[1] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D4194u64;
                n.w32((n.r[15] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802D4194 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[31] = 0xFFFFFFFF802D41A0u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x802DB730; return;
            }
            0x802D41A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D41A8u64;
                n.cycles = cyc; n.pc = 0x802DC2D0; return;
            }
            0x802D41A8 => {
                cyc += 3;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802D41B4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4250; return;
            }
            0x802D41B4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                n.r[25] = n.r[8] & n.r[1];
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802D41DC;
                } else {
                    cur_pc = 0x802D41C8;
                }
            }
            0x802D41C8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r[25];
                n.r[10] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6590), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6594), n.r[11] as u32);
                cur_pc = 0x802D41DC;
            }
            0x802D41DC => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x6594)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x6590)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D41F8u64;
                n.r[7] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d41f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D41F8 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D4214u64;
                n.r[7] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802D4214 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x30C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6590), n.r[2] as u32);
                let b_taken = n.r[9] != 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6594), n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x802D423C;
                } else {
                    cur_pc = 0x802D422C;
                }
            }
            0x802D422C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x31C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D423Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802DB7B0; return;
            }
            0x802D423C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4250 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4600000u64;
                n.r[6] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802D4258;
            }
            0x802D4258 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[6] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D427C;
                } else {
                    cur_pc = 0x802D4268;
                }
            }
            0x802D4268 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[6] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = n.r[6] & 0x3u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D4268; return; }
                    cur_pc = 0x802D4268;
                } else {
                    cur_pc = 0x802D427C;
                }
            }
            0x802D427C => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x308)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[2] = 0u64;
                n.r[9] = n.r[8] | n.r[4];
                n.r[10] = n.r[9] | n.r[1];
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[5] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d42b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D42B0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r[12];
                n.r[14] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802E0000u64;
                n.r[9] = n.r[24];
                n.r[1] = if n.r[9] < 0x10u64 { 1 } else { 0 };
                n.r[8] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4330 => {
                cyc += 33;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0xF4), n.r[11] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0xF0), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC2C8)) as i32 as i64 as u64;
                n.r[15] = n.r[12];
                n.r[14] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x104), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0x3F0000u64;
                n.r[24] = n.r[24] | 0xFF01u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[8] = 0xFF03u64;
                n.w32((n.r[9] as u32).wrapping_add(0x118), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x3F0000u64;
                n.r[11] = n.r[10] & n.r[1];
                n.r[25] = ((n.r[11] as u32) >> 16) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x128), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0x1000000u64;
                n.r[14] = n.r[14] | 0x800u64;
                n.w32((n.r[15] as u32).wrapping_add(0x12C), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[13] as u32).wrapping_add(0x18), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[24] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x802D43B0;
            }
            0x802D43B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D43B8u64;
                n.w16((n.r[9] as u32).wrapping_add(0x12), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d43b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D43B8 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x776C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D43E0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x776C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D43E0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4400 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802D4418u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D4418 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[16] = n.r[2];
                n.r[17] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    cur_pc = 0x802D445C;
                } else {
                    cur_pc = 0x802D4430;
                }
            }
            0x802D4430 => {
                cyc += 2;
                let b_taken = n.r[17] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D44DC; return;
                } else {
                    cur_pc = 0x802D4438;
                }
            }
            0x802D4438 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x10), n.r[15] as u16);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D4454u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802D4454 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D44DC; return;
                } else {
                    cur_pc = 0x802D445C;
                }
            }
            0x802D445C => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D447C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D446C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d446c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D446C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    cur_pc = 0x802D44A0;
                } else {
                    cur_pc = 0x802D447C;
                }
            }
            0x802D447C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = 0x2u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x10), n.r[10] as u16);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D4498u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802D4498 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D44DC;
                } else {
                    cur_pc = 0x802D44A0;
                }
            }
            0x802D44A0 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0x8u64;
                n.w16((n.r[13] as u32).wrapping_add(0x10), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D44BCu64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802D44BC => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D44C8u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802D44C8 => {
                cyc += 5;
                n.r[17] = n.r[2];
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D44DCu64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802D44DC => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x802D44FC;
                } else {
                    cur_pc = 0x802D44EC;
                }
            }
            0x802D44EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D44F4u64;
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            0x802D44F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4534; return;
                } else {
                    cur_pc = 0x802D44FC;
                }
            }
            0x802D44FC => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4534; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4520; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4520(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4520 => {
                cyc += 5;
                n.r[11] = 0x2u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x10), n.r[11] as u16);
                n.r[31] = 0xFFFFFFFF802D4534u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC0A0; return;
            }
            0x802D4534 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D453Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D453C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4550 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4100000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4560 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65A0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D46CC; return;
                } else {
                    cur_pc = 0x802D4584;
                }
            }
            0x802D4584 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D4594u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802D4594 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDF58)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D45ACu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802D45AC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7780)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D45C4; return;
                } else {
                    cur_pc = 0x802D45BC;
                }
            }
            0x802D45BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D45C4u64;
                n.cycles = cyc; n.pc = 0x802DC3B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d45c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D45C4 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0x22220000u64;
                n.r[6] = n.r[6] | 0x2222u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D45DCu64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x802D45DC => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D45ECu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802DC470; return;
            }
            0x802D45EC => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D4614;
                } else {
                    cur_pc = 0x802D4604;
                }
            }
            0x802D4604 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802D4614u64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D46E0; return;
            }
            0x802D4614 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D461Cu64;
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d461c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D461C => {
                cyc += 32;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0x1u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCD90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDF40)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x65A0), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x65A4), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x65AC), n.r[12] as u32);
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[14] = 0xFFFFFFFF802E0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCF40)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x65A8), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF2D8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC490)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x65B0), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x65B4), n.r[14] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x65A0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC570)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = n.r[10];
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802D469Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x802D469C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D46A8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802D46A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D46B0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D46B0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D46CC; return;
                } else {
                    cur_pc = 0x802D46C0;
                }
            }
            0x802D46C0 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802D46CCu64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D46E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d46cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D46CC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D46E0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D46F8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D46F8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4714;
                } else {
                    cur_pc = 0x802D4708;
                }
            }
            0x802D4708 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                cur_pc = 0x802D4714;
            }
            0x802D4714 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[25] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D47A4; return;
                } else {
                    cur_pc = 0x802D4728;
                }
            }
            0x802D4728 => {
                cyc += 6;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D476C; return;
                } else {
                    cur_pc = 0x802D4740;
                }
            }
            0x802D4740 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D476C; return;
                } else {
                    cur_pc = 0x802D4750;
                }
            }
            0x802D4750 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D475Cu64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x802DC370; return;
            }
            0x802D475C => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D476Cu64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d476c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D476C => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D47A4;
                } else {
                    cur_pc = 0x802D4790;
                }
            }
            0x802D4790 => {
                cyc += 5;
                n.r[8] = 0x2u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.r[31] = 0xFFFFFFFF802D47A4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC0A0; return;
            }
            0x802D47A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D47ACu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D47AC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D47C0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802D47E4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D47E4 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D485C; return;
                } else {
                    cur_pc = 0x802D4800;
                }
            }
            0x802D4800 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4834; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4810; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4810 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[8] = 0x8u64;
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D482Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC0A0; return;
            }
            0x802D482C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D4844;
                } else {
                    cur_pc = 0x802D4834;
                }
            }
            0x802D4834 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D483Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D483C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D48F4; return;
                } else {
                    cur_pc = 0x802D4844;
                }
            }
            0x802D4844 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4800; return;
                } else {
                    cur_pc = 0x802D485C;
                }
            }
            0x802D485C => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[25] as i32);
                n.r[17] = n.hi;
                n.r[10] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802D489C;
                } else {
                    cur_pc = 0x802D4898;
                }
            }
            0x802D4898 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4898); return;
            }
            0x802D489C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D48B4; return;
                } else {
                    cur_pc = 0x802D48A8;
                }
            }
            0x802D48A8 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D48B4; return;
                } else {
                    cur_pc = 0x802D48B0;
                }
            }
            0x802D48B0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D48B0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d48b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D48B4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802D48E8;
                } else {
                    cur_pc = 0x802D48D4;
                }
            }
            0x802D48D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D48DCu64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802D48DC => {
                cyc += 3;
                n.r[18] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D48E8u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802D48E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D48F0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D48F0 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802D48F4;
            }
            0x802D48F4 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4910 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802D4930u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D4930 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4988; return;
                } else {
                    cur_pc = 0x802D4944;
                }
            }
            0x802D4944 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4960; return;
                } else {
                    cur_pc = 0x802D4950;
                }
            }
            0x802D4950 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4958u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4958 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4A34; return;
                } else {
                    cur_pc = 0x802D4960;
                }
            }
            0x802D4960 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[25] = 0x8u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.r[31] = 0xFFFFFFFF802D4978u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC0A0; return;
            }
            0x802D4978 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4944; return;
                } else {
                    cur_pc = 0x802D4988;
                }
            }
            0x802D4988 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802D49B0;
                } else {
                    cur_pc = 0x802D4994;
                }
            }
            0x802D4994 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[25] as u32);
                cur_pc = 0x802D49B0;
            }
            0x802D49B0 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.div(n.r[10] as i32, n.r[12] as i32);
                n.r[14] = n.hi;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802D49DC;
                } else {
                    cur_pc = 0x802D49D8;
                }
            }
            0x802D49D8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D49D8); return;
            }
            0x802D49DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D49F4; return;
                } else {
                    cur_pc = 0x802D49E8;
                }
            }
            0x802D49E8 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D49F4; return;
                } else {
                    cur_pc = 0x802D49F0;
                }
            }
            0x802D49F0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D49F0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d49f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D49F4 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802D4A28;
                } else {
                    cur_pc = 0x802D4A14;
                }
            }
            0x802D4A14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4A1Cu64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802D4A1C => {
                cyc += 3;
                n.r[17] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D4A28u64;
                n.r[4] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802D4A28 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4A30u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D4A30 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802D4A34;
            }
            0x802D4A34 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4A50 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802D4A64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D4A64 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[16] = n.r[2];
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4A8C; return;
                } else {
                    cur_pc = 0x802D4A74;
                }
            }
            0x802D4A74 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[25] = n.r[24] | 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[15] as u32, n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4AA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4A8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4a8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4A8C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFDFu64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.r[10] = n.r[9] & n.r[1];
                n.w16(n.r[8] as u32, n.r[10] as u16);
                cur_pc = 0x802D4AA4;
            }
            0x802D4AA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4AACu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D4AAC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4AC0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802D4AD0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D4AD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4AD8u64;
                n.r[16] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x802D4AD8 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0xCE8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0xCF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[4] = n.r[16];
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802D4B10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4b10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4B10 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r[25];
                n.r[3] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = 0x0u64;
                n.r[1] = if n.r[3] < n.r[13] { 1 } else { 0 };
                n.r[2] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4B50 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[14] >> (n.r[15] as u32 & 63);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4B7C => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4BA4;
                } else {
                    cur_pc = 0x802D4BA0;
                }
            }
            0x802D4BA0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4BA0); return;
            }
            0x802D4BA4 => {
                cyc += 5;
                n.r[2] = n.hi;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4bb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4BB8 => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4BE0;
                } else {
                    cur_pc = 0x802D4BDC;
                }
            }
            0x802D4BDC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4BDC); return;
            }
            0x802D4BE0 => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4BF4 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[14] << (n.r[15] as u32 & 63);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4C20 => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4C48;
                } else {
                    cur_pc = 0x802D4C44;
                }
            }
            0x802D4C44 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4C44); return;
            }
            0x802D4C48 => {
                cyc += 5;
                n.r[2] = n.hi;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4c5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4C5C => {
                cyc += 10;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddiv(n.r[14] as i64, n.r[15] as i64);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4C88;
                } else {
                    cur_pc = 0x802D4C84;
                }
            }
            0x802D4C84 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4C84); return;
            }
            0x802D4C88 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    cur_pc = 0x802D4CA4;
                } else {
                    cur_pc = 0x802D4C94;
                }
            }
            0x802D4C94 => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x802D4CA4;
                } else {
                    cur_pc = 0x802D4CA0;
                }
            }
            0x802D4CA0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4CA0); return;
            }
            0x802D4CA4 => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4CB8 => {
                cyc += 12;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.dmultu(n.r[14], n.r[15]);
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4ce8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4CE8 => {
                cyc += 9;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[24] = n.r[15];
                n.r[25] = n.r[24];
                n.ddivu(n.r[14], n.r[25]);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4D10;
                } else {
                    cur_pc = 0x802D4D0C;
                }
            }
            0x802D4D0C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4D0C); return;
            }
            0x802D4D10 => {
                cyc += 9;
                n.r[8] = n.lo;
                n.w64(n.r[4] as u32, n.r[8]);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[11] = n.r[10];
                n.r[12] = n.r[11];
                n.ddivu(n.r[9], n.r[12]);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4D38;
                } else {
                    cur_pc = 0x802D4D34;
                }
            }
            0x802D4D34 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4D34); return;
            }
            0x802D4D38 => {
                cyc += 4;
                n.r[13] = n.hi;
                n.w64(n.r[5] as u32, n.r[13]);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4D48 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.ddiv(n.r[14] as i64, n.r[15] as i64);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D4D78;
                } else {
                    cur_pc = 0x802D4D74;
                }
            }
            0x802D4D74 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4D74); return;
            }
            0x802D4D78 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4D94; return;
                } else {
                    cur_pc = 0x802D4D84;
                }
            }
            0x802D4D84 => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4D94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4D90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4d90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4D90 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D4D90); return;
            }
            0x802D4D94 => {
                cyc += 4;
                n.r[24] = n.hi;
                n.w64(n.r[29] as u32, n.r[24]);
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D4DAC;
                } else {
                    cur_pc = 0x802D4DA4;
                }
            }
            0x802D4DA4 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802D4DC4;
                } else {
                    cur_pc = 0x802D4DAC;
                }
            }
            0x802D4DAC => {
                cyc += 3;
                n.r[25] = n.r64(n.r[29] as u32);
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802D4DD4;
                } else {
                    cur_pc = 0x802D4DB8;
                }
            }
            0x802D4DB8 => {
                cyc += 3;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D4DD4;
                } else {
                    cur_pc = 0x802D4DC4;
                }
            }
            0x802D4DC4 => {
                cyc += 5;
                n.r[9] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r[9].wrapping_add(n.r[10]);
                n.w64(n.r[29] as u32, n.r[11]);
                cur_pc = 0x802D4DD4;
            }
            0x802D4DD4 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4DE4 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[14] as i64) >> (n.r[15] as u32 & 63)) as u64;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4E10 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4E20 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4E58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4E40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4e40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4E40 => {
                cyc += 3;
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x1FFF0000u64;
                if b_taken {
                    cur_pc = 0x802D4E58;
                } else {
                    cur_pc = 0x802D4E4C;
                }
            }
            0x802D4E4C => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14] & n.r[1];
                if b_taken {
                    cur_pc = 0x802D4E8C;
                } else {
                    cur_pc = 0x802D4E58;
                }
            }
            0x802D4E58 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[1] = if n.r[15] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFFC0000000u64;
                if b_taken {
                    cur_pc = 0x802D4E84;
                } else {
                    cur_pc = 0x802D4E6C;
                }
            }
            0x802D4E6C => {
                cyc += 3;
                n.r[1] = if n.r[15] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x1FFF0000u64;
                if b_taken {
                    cur_pc = 0x802D4E84;
                } else {
                    cur_pc = 0x802D4E78;
                }
            }
            0x802D4E78 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x802D4E8C;
                } else {
                    cur_pc = 0x802D4E84;
                }
            }
            0x802D4E84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D4E8Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DCAF0; return;
            }
            0x802D4E8C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4EA0 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4EE8; return;
                } else {
                    cur_pc = 0x802D4EA8;
                }
            }
            0x802D4EA8 => {
                cyc += 4;
                n.r[11] = 0x2000u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4EF0; return;
                } else {
                    cur_pc = 0x802D4EB8;
                }
            }
            0x802D4EB8 => {
                cyc += 5;
                n.r[8] = n.r[4];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D4EE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D4ECC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4ecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4ECC => {
                cyc += 4;
                n.r[10] = n.r[8] & 0xFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D4ED8;
            }
            0x802D4ED8 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D4ED8; return; }
                    cur_pc = 0x802D4ED8;
                } else {
                    cur_pc = 0x802D4EE8;
                }
            }
            0x802D4EE8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4EF0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x802D4EFC;
            }
            0x802D4EFC => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D4EFC; return; }
                    cur_pc = 0x802D4EFC;
                } else {
                    cur_pc = 0x802D4F0C;
                }
            }
            0x802D4F0C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4F20 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D4F3Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            0x802D4F3C => {
                cyc += 11;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(4, (n.r[4] as u32).wrapping_add(0x30));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(6, (n.r[4] as u32).wrapping_add(0x34));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(8, (n.r[4] as u32).wrapping_add(0x38));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4f68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4F68 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D4F88u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            0x802D4F88 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x74));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[31] = 0xFFFFFFFF802D4FACu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D4FAC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D4FC0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D4FDCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d4fdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D4FDC => {
                cyc += 33;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(1, 0, 4, 6);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_s(3, 10, 8, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFC0000000u64;
                n.fpu_s(1, 12, 16, 18);
                n.r[3] = 0u64;
                n.r[4] = 0x4u64;
                n.fpu_swc1(10, n.r[2] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 2, 14, 4);
                n.fpu_s(3, 4, 10, 12);
                n.fpu_s(3, 8, 6, 2);
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0x28));
                n.fpu_swc1(8, (n.r[2] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(0, 10, 6, 8);
                n.fpu_s(7, 4, 10, 0);
                n.fpu_s(3, 6, 4, 0);
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_add(0x30));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(0, 10, 14, 8);
                n.cycles = cyc; n.pc = 0x802D505C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d505c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D505C => {
                cyc += 18;
                n.fpu_s(0, 8, 16, 18);
                n.fpu_s(7, 4, 10, 0);
                n.fpu_s(7, 10, 8, 0);
                n.fpu_s(3, 6, 4, 2);
                n.fpu_s(3, 4, 10, 12);
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_add(0x34));
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_add(0x3C));
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0x38));
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(8, n.r[2] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[2] as u32).wrapping_add(0x4));
                n.fpu_s(2, 12, 8, 0);
                n.fpu_lwc1(14, (n.r[2] as u32).wrapping_add(0x8));
                let b_taken = n.r[3] == n.r[4];
                n.fpu_lwc1(16, (n.r[2] as u32).wrapping_add(0xC));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D50E0; return;
                } else {
                    cur_pc = 0x802D50A4;
                }
            }
            0x802D50A4 => {
                cyc += 15;
                n.fpu_s(2, 10, 18, 0);
                n.fpu_lwc1(8, (n.r[2] as u32).wrapping_add(0x10));
                n.fpu_lwc1(18, (n.r[2] as u32).wrapping_add(0x14));
                n.fpu_s(2, 6, 14, 0);
                n.fpu_lwc1(14, (n.r[2] as u32).wrapping_add(0x18));
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 16, 0);
                n.fpu_lwc1(16, (n.r[2] as u32).wrapping_add(0x1C));
                n.fpu_swc1(12, n.r[2] as u32);
                n.fpu_s(2, 12, 8, 0);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_add(0x4));
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_add(0x8));
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[4];
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_sub(0x4));
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D50A4; return; }
                    cur_pc = 0x802D50A4;
                } else {
                    n.cycles = cyc; n.pc = 0x802D50E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d50e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D50E0 => {
                cyc += 13;
                n.fpu_s(2, 10, 18, 0);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_swc1(12, (n.r[2] as u32).wrapping_sub(0x10));
                n.fpu_s(2, 6, 14, 0);
                n.fpu_s(2, 4, 16, 0);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_sub(0xC));
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_sub(0x8));
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_sub(0x4));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5114 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.fpu_mtc1(16, n.r[7] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x84));
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[5] = n.fpu_mfc1(12);
                n.r[6] = n.fpu_mfc1(14);
                n.r[7] = n.fpu_mfc1(16);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF802D5160u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D4FC0; return;
            }
            0x802D5160 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D516Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D516C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5180(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5180 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_mtc1(14, n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D51A0u64;
                n.fpu_swc1(14, (n.r[29] as u32).wrapping_add(0x38));
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            0x802D51A0 => {
                cyc += 11;
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x38));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x2610));
                n.fpu_s(33, 4, 14, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_d(32, 14, 8, 0);
                n.fpu_s(3, 12, 14, 10);
                n.r[31] = 0xFFFFFFFF802D51CCu64;
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D68F0; return;
            }
            0x802D51CC => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF802D51D8u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d51d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D51D8 => {
                cyc += 33;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(3, 2, 4, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x44));
                n.r[1] = 0xFFFFFFFFBF800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 18, 14, 16);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_s(1, 12, 14, 16);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0x2C));
                n.r[3] = 0u64;
                n.r[4] = 0x4u64;
                n.fpu_s(3, 10, 18, 12);
                n.fpu_swc1(2, (n.r[2] as u32).wrapping_add(0x14));
                n.fpu_s(3, 8, 2, 6);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_add(0x28));
                n.fpu_swc1(8, n.r[2] as u32);
                n.fpu_s(2, 8, 6, 14);
                n.fpu_mtc1(6, 0u32);
                n.fpu_swc1(6, (n.r[2] as u32).wrapping_add(0x3C));
                n.fpu_s(2, 10, 8, 16);
                n.fpu_s(3, 4, 10, 12);
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0x38));
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_lwc1(6, n.r[2] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[2] as u32).wrapping_add(0x4));
                cur_pc = 0x802D5258;
            }
            0x802D5258 => {
                cyc += 4;
                n.fpu_s(2, 10, 6, 0);
                n.fpu_lwc1(12, (n.r[2] as u32).wrapping_add(0x8));
                let b_taken = n.r[3] == n.r[4];
                n.fpu_lwc1(14, (n.r[2] as u32).wrapping_add(0xC));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D52A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D5268; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5268(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5268 => {
                cyc += 15;
                n.fpu_s(2, 8, 16, 0);
                n.fpu_lwc1(6, (n.r[2] as u32).wrapping_add(0x10));
                n.fpu_lwc1(16, (n.r[2] as u32).wrapping_add(0x14));
                n.fpu_s(2, 4, 12, 0);
                n.fpu_lwc1(12, (n.r[2] as u32).wrapping_add(0x18));
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(2, 2, 14, 0);
                n.fpu_lwc1(14, (n.r[2] as u32).wrapping_add(0x1C));
                n.fpu_swc1(10, n.r[2] as u32);
                n.fpu_s(2, 10, 6, 0);
                n.fpu_swc1(8, (n.r[2] as u32).wrapping_add(0x4));
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0x8));
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[4];
                n.fpu_swc1(2, (n.r[2] as u32).wrapping_sub(0x4));
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D5268; return; }
                    cur_pc = 0x802D5268;
                } else {
                    cur_pc = 0x802D52A4;
                }
            }
            0x802D52A4 => {
                cyc += 11;
                n.fpu_s(2, 8, 16, 0);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_sub(0x10));
                n.fpu_s(2, 4, 12, 0);
                n.fpu_s(2, 2, 14, 0);
                n.fpu_swc1(8, (n.r[2] as u32).wrapping_sub(0xC));
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_sub(0x8));
                n.fpu_swc1(2, (n.r[2] as u32).wrapping_sub(0x4));
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D53A0; return;
                } else {
                    cur_pc = 0x802D52D0;
                }
            }
            0x802D52D0 => {
                cyc += 8;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 0, 18, 0);
                n.r[14] = 0xFFFFu64;
                n.fpu_d(62, 0, 0, 8);
                n.r[1] = 0x41000000u64;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_mtc1(11, n.r[1] as u32);
                    n.cycles = cyc; n.pc = 0x802D52FC; return;
                } else {
                    cur_pc = 0x802D52F0;
                }
            }
            0x802D52F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[5] as u32, n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D53A0; return;
                } else {
                    cur_pc = 0x802D52F8;
                }
            }
            0x802D52F8 => {
                cyc += 2;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x802D52FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d52fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D52FC => {
                cyc += 14;
                n.fpu_mtc1(10, 0u32);
                n.r[24] = 0x1u64;
                n.r[1] = 0x41E00000u64;
                n.fpu_d(3, 4, 10, 0);
                n.r[8] = 0x1u64;
                n.r[15] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_d(36, 6, 4, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[24] = n.fpu_mfc1(6);
                    cur_pc = 0x802D5380;
                } else {
                    cur_pc = 0x802D5334;
                }
            }
            0x802D5334 => {
                cyc += 12;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[24] = 0x1u64;
                n.fpu_d(1, 6, 4, 6);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_d(36, 6, 6, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x802D5374;
                } else {
                    cur_pc = 0x802D5364;
                }
            }
            0x802D5364 => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r[24] | n.r[1];
                if b_taken {
                    cur_pc = 0x802D538C;
                } else {
                    cur_pc = 0x802D5374;
                }
            }
            0x802D5374 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802D538C;
                } else {
                    cur_pc = 0x802D537C;
                }
            }
            0x802D537C => {
                cyc += 2;
                n.r[24] = n.fpu_mfc1(6);
                cur_pc = 0x802D5380;
            }
            0x802D5380 => {
                cyc += 3;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D5374; return; }
                    cur_pc = 0x802D5374;
                } else {
                    cur_pc = 0x802D538C;
                }
            }
            0x802D538C => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.r[25] = n.r[24] & 0xFFFFu64;
                let b_taken = (n.r[25] as i64) > 0;
                n.w16(n.r[5] as u32, n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D53A0; return;
                } else {
                    cur_pc = 0x802D539C;
                }
            }
            0x802D539C => {
                cyc += 2;
                n.w16(n.r[5] as u32, n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x802D53A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d53a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D53A0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D53B0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.fpu_mtc1(12, n.r[6] as u32);
                n.fpu_mtc1(14, n.r[7] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x80));
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[6] = n.fpu_mfc1(12);
                n.r[7] = n.fpu_mfc1(14);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF802D53ECu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D5180; return;
            }
            0x802D53EC => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D53F8u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D53F8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5410 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x2600));
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = n.r[4];
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D544Cu64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x20A0));
                n.cycles = cyc; n.pc = 0x802DB900; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d544c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D544C => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x20A0));
                n.fpu_s(2, 12, 12, 6);
                n.r[31] = 0xFFFFFFFF802D5464u64;
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            0x802D5464 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[31] = 0xFFFFFFFF802D5470u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x34));
                n.cycles = cyc; n.pc = 0x802D68F0; return;
            }
            0x802D5470 => {
                cyc += 20;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x44));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(2, 6, 10, 4);
                n.r[4] = n.r[16];
                n.fpu_s(1, 2, 8, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_s(2, 16, 6, 2);
                n.fpu_s(2, 6, 4, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_s(2, 18, 6, 2);
                n.fpu_s(2, 4, 8, 10);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(2, 6, 4, 2);
                n.r[31] = 0xFFFFFFFF802D54C0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d54c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D54C0 => {
                cyc += 33;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x40));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(2, 0, 8, 8);
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(1, 4, 10, 0);
                n.fpu_s(2, 6, 4, 12);
                n.fpu_s(0, 8, 6, 0);
                n.fpu_swc1(8, n.r[16] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(2, 4, 10, 14);
                n.fpu_s(1, 6, 18, 4);
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x24));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(2, 10, 8, 14);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 4, 10, 18);
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x18));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_s(2, 2, 6, 6);
                n.fpu_s(1, 10, 8, 2);
                n.fpu_s(2, 4, 10, 12);
                n.fpu_s(0, 6, 4, 2);
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(2, 10, 8, 14);
                n.fpu_s(0, 6, 10, 4);
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D5540; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5540(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5540 => {
                cyc += 25;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(2, 4, 10, 14);
                n.fpu_s(1, 6, 8, 4);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x8));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(2, 0, 10, 10);
                n.fpu_s(1, 4, 8, 0);
                n.fpu_s(2, 6, 4, 12);
                n.fpu_s(0, 10, 6, 0);
                n.fpu_swc1(10, (n.r[16] as u32).wrapping_add(0x28));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(2, 4, 8, 14);
                n.fpu_s(1, 6, 16, 4);
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x10));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(2, 8, 10, 14);
                n.fpu_s(0, 4, 8, 16);
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x4));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D55A4 => {
                cyc += 4;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.fpu_mtc1(16, n.r[7] as u32);
                cur_pc = 0x802D55B0;
            }
            0x802D55B0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x70));
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.r[5] = n.fpu_mfc1(12);
                n.r[6] = n.fpu_mfc1(14);
                n.r[7] = n.fpu_mfc1(16);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D55D8u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802D55D8 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D55E4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d55e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D55E4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5600 => {
                cyc += 33;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.fpu_lwc1(4, n.r[4] as u32);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.fpu_lwc1(8, (n.r[4] as u32).wrapping_add(0x10));
                n.fpu_s(2, 6, 4, 12);
                n.fpu_mtc1(16, n.r[7] as u32);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x20));
                n.fpu_s(2, 10, 8, 14);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 4, 16);
                n.fpu_s(0, 18, 6, 10);
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_add(0x30));
                n.fpu_s(0, 6, 18, 8);
                n.fpu_s(0, 4, 10, 6);
                n.fpu_swc1(4, n.r[14] as u32);
                n.fpu_lwc1(18, (n.r[4] as u32).wrapping_add(0x4));
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_add(0x14));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 18, 12);
                n.fpu_lwc1(18, (n.r[4] as u32).wrapping_add(0x24));
                n.fpu_s(2, 6, 10, 14);
                n.fpu_s(0, 4, 8, 6);
                n.fpu_s(2, 10, 18, 16);
                n.fpu_lwc1(6, (n.r[4] as u32).wrapping_add(0x34));
                n.fpu_s(0, 8, 4, 10);
                n.fpu_s(0, 18, 6, 8);
                n.fpu_swc1(18, n.r[15] as u32);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x8));
                n.fpu_lwc1(6, (n.r[4] as u32).wrapping_add(0x18));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 4, 12);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x28));
                n.cycles = cyc; n.pc = 0x802D5680; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5680(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5680 => {
                cyc += 8;
                n.fpu_s(2, 8, 6, 14);
                n.fpu_s(0, 18, 10, 8);
                n.fpu_s(2, 6, 4, 16);
                n.fpu_lwc1(8, (n.r[4] as u32).wrapping_add(0x38));
                n.fpu_s(0, 10, 18, 6);
                n.fpu_s(0, 4, 8, 10);
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(4, n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D56A0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.fpu_mtc1(0, 0u32);
                n.r[3] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[7] = n.r[4];
                n.r[8] = n.r[5];
                n.r[10] = 0x10u64;
                cur_pc = 0x802D56BC;
            }
            0x802D56BC => {
                cyc += 11;
                n.r[4] = 0u64;
                n.r[5] = n.r[3];
                n.r[9] = n.r[8];
                n.fpu_swc1(0, n.r[5] as u32);
                n.fpu_lwc1(12, n.r[9] as u32);
                n.fpu_lwc1(14, n.r[7] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[5] as u32);
                n.fpu_s(2, 18, 14, 12);
                let b_taken = n.r[4] == n.r[10];
                if b_taken {
                    n.fpu_s(0, 14, 16, 18);
                    n.cycles = cyc; n.pc = 0x802D5764; return;
                } else {
                    cur_pc = 0x802D56E8;
                }
            }
            0x802D56E8 => {
                cyc += 2;
                n.fpu_s(0, 14, 16, 18);
                n.cycles = cyc; n.pc = 0x802D56EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d56ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D56EC => {
                cyc += 29;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_swc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(14, (n.r[7] as u32).wrapping_add(0x4));
                n.fpu_lwc1(12, (n.r[9] as u32).wrapping_add(0xC));
                n.fpu_lwc1(10, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_s(2, 12, 14, 12);
                n.fpu_s(0, 12, 10, 12);
                n.fpu_swc1(12, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(12, (n.r[7] as u32).wrapping_add(0x8));
                n.fpu_lwc1(10, (n.r[9] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_s(2, 10, 12, 10);
                n.fpu_s(0, 10, 14, 10);
                n.fpu_swc1(10, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(10, (n.r[7] as u32).wrapping_add(0xC));
                n.fpu_lwc1(14, (n.r[9] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(12, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_swc1(0, n.r[5] as u32);
                n.fpu_s(2, 14, 10, 14);
                n.fpu_lwc1(16, n.r[5] as u32);
                n.fpu_s(0, 14, 12, 14);
                n.fpu_swc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(14, n.r[7] as u32);
                n.fpu_lwc1(12, n.r[9] as u32);
                n.fpu_s(2, 18, 14, 12);
                let b_taken = n.r[4] != n.r[10];
                if b_taken {
                    n.fpu_s(0, 14, 16, 18);
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D56EC; return; }
                    cur_pc = 0x802D56EC;
                } else {
                    cur_pc = 0x802D5760;
                }
            }
            0x802D5760 => {
                cyc += 2;
                n.fpu_s(0, 14, 16, 18);
                n.cycles = cyc; n.pc = 0x802D5764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5764(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5764 => {
                cyc += 25;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_swc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(12, (n.r[9] as u32).wrapping_add(0xC));
                n.fpu_lwc1(14, (n.r[7] as u32).wrapping_add(0x4));
                n.fpu_lwc1(10, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_s(2, 12, 14, 12);
                n.fpu_s(0, 12, 10, 12);
                n.fpu_swc1(12, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(10, (n.r[9] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(12, (n.r[7] as u32).wrapping_add(0x8));
                n.fpu_lwc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_s(2, 10, 12, 10);
                n.fpu_s(0, 10, 14, 10);
                n.fpu_swc1(10, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_lwc1(14, (n.r[9] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(10, (n.r[7] as u32).wrapping_add(0xC));
                n.fpu_lwc1(12, (n.r[5] as u32).wrapping_sub(0x4));
                n.fpu_s(2, 14, 10, 14);
                n.fpu_s(0, 14, 12, 14);
                n.fpu_swc1(14, (n.r[5] as u32).wrapping_sub(0x4));
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if n.r[3] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D56BC; return;
                } else {
                    cur_pc = 0x802D57C8;
                }
            }
            0x802D57C8 => {
                cyc += 4;
                n.r[3] = n.r[6];
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                cur_pc = 0x802D57D4;
            }
            0x802D57D4 => {
                cyc += 11;
                n.fpu_lwc1(6, n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[3] as u32).wrapping_sub(0x10));
                n.fpu_lwc1(8, (n.r[4] as u32).wrapping_sub(0xC));
                n.fpu_swc1(8, (n.r[3] as u32).wrapping_sub(0xC));
                n.fpu_lwc1(16, (n.r[4] as u32).wrapping_sub(0x8));
                n.fpu_swc1(16, (n.r[3] as u32).wrapping_sub(0x8));
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_sub(0x4));
                let b_taken = n.r[4] != n.r[2];
                n.fpu_swc1(10, (n.r[3] as u32).wrapping_sub(0x4));
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D57D4; return; }
                    cur_pc = 0x802D57D4;
                } else {
                    cur_pc = 0x802D5800;
                }
            }
            0x802D5800 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5810 => {
                cyc += 10;
                n.r[1] = 0x47800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[2] = n.r[5];
                n.r[3] = ((n.r[5] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = n.r[4];
                n.r[12] = 0x4u64;
                n.r[11] = 0x2u64;
                n.r[10] = 0xFFFFFFFFFFFF0000u64;
                cur_pc = 0x802D5834;
            }
            0x802D5834 => {
                cyc += 8;
                n.r[4] = 0u64;
                n.r[8] = n.r[7];
                n.fpu_lwc1(14, (n.r[8] as u32).wrapping_add(0x4));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_lwc1(18, n.r[8] as u32);
                n.fpu_s(2, 16, 14, 0);
                let b_taken = n.r[4] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D58B4; return;
                } else {
                    cur_pc = 0x802D5854;
                }
            }
            0x802D5854 => {
                cyc += 24;
                n.fpu_s(2, 14, 18, 0);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(13, 12, 16, 0);
                n.fpu_s(13, 14, 14, 0);
                n.r[9] = n.fpu_mfc1(12);
                n.r[5] = n.fpu_mfc1(14);
                n.r[25] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[13] = n.r[25] & 0xFFFFu64;
                n.r[24] = n.r[5] & n.r[10];
                n.r[14] = n.r[24] | n.r[13];
                n.r[15] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] & n.r[10];
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[14] as u32);
                n.r[24] = n.r[9] & 0xFFFFu64;
                n.r[13] = n.r[25] | n.r[24];
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[13] as u32);
                n.fpu_lwc1(14, (n.r[8] as u32).wrapping_add(0x4));
                n.fpu_lwc1(18, n.r[8] as u32);
                n.fpu_s(2, 16, 14, 0);
                let b_taken = n.r[4] != n.r[11];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D5854; return; }
                    cur_pc = 0x802D5854;
                } else {
                    n.cycles = cyc; n.pc = 0x802D58B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d58b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D58B4 => {
                cyc += 21;
                n.fpu_s(2, 14, 18, 0);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_s(13, 12, 16, 0);
                n.fpu_s(13, 14, 14, 0);
                n.r[9] = n.fpu_mfc1(12);
                n.r[5] = n.fpu_mfc1(14);
                n.r[25] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[13] = n.r[25] & 0xFFFFu64;
                n.r[24] = n.r[5] & n.r[10];
                n.r[14] = n.r[24] | n.r[13];
                n.r[15] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] & n.r[10];
                n.r[24] = n.r[9] & 0xFFFFu64;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[14] as u32);
                n.r[13] = n.r[25] | n.r[24];
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[13] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[12];
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D5834; return;
                } else {
                    cur_pc = 0x802D5908;
                }
            }
            0x802D5908 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5910 => {
                cyc += 10;
                n.r[1] = 0x3F800000u64;
                n.r[3] = n.r[4];
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0x1u64;
                n.r[2] = 0u64;
                n.r[7] = 0x4u64;
                n.r[6] = 0x3u64;
                n.r[5] = 0x2u64;
                cur_pc = 0x802D5934;
            }
            0x802D5934 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.fpu_swc1(2, n.r[3] as u32);
                    cur_pc = 0x802D5948;
                } else {
                    cur_pc = 0x802D593C;
                }
            }
            0x802D593C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x802D5948;
                } else {
                    cur_pc = 0x802D5944;
                }
            }
            0x802D5944 => {
                cyc += 2;
                n.fpu_swc1(2, n.r[3] as u32);
                cur_pc = 0x802D5948;
            }
            0x802D5948 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[4];
                if b_taken {
                    n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0x4));
                    n.cycles = cyc; n.pc = 0x802D595C; return;
                } else {
                    cur_pc = 0x802D5950;
                }
            }
            0x802D5950 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, (n.r[3] as u32).wrapping_add(0x4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D595C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D5958; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5958 => {
                cyc += 2;
                n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0x4));
                cur_pc = 0x802D595C;
            }
            0x802D595C => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[5];
                if b_taken {
                    n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0x8));
                    cur_pc = 0x802D5970;
                } else {
                    cur_pc = 0x802D5964;
                }
            }
            0x802D5964 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, (n.r[3] as u32).wrapping_add(0x8));
                if b_taken {
                    cur_pc = 0x802D5970;
                } else {
                    cur_pc = 0x802D596C;
                }
            }
            0x802D596C => {
                cyc += 2;
                n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0x8));
                cur_pc = 0x802D5970;
            }
            0x802D5970 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[6];
                if b_taken {
                    n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0xC));
                    cur_pc = 0x802D5984;
                } else {
                    cur_pc = 0x802D5978;
                }
            }
            0x802D5978 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, (n.r[3] as u32).wrapping_add(0xC));
                if b_taken {
                    cur_pc = 0x802D5984;
                } else {
                    cur_pc = 0x802D5980;
                }
            }
            0x802D5980 => {
                cyc += 2;
                n.fpu_swc1(2, (n.r[3] as u32).wrapping_add(0xC));
                cur_pc = 0x802D5984;
            }
            0x802D5984 => {
                cyc += 3;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[7];
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D5934; return;
                } else {
                    cur_pc = 0x802D5990;
                }
            }
            0x802D5990 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5998 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802D59ACu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d59ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D59AC => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D59B8u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D59B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D59C8 => {
                cyc += 3;
                n.r[1] = 0x47800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                cur_pc = 0x802D59D0;
            }
            0x802D59D0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[3] = ((n.r[5] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[8] = n.r[4];
                n.r[12] = 0x4u64;
                n.r[11] = 0x2u64;
                n.r[10] = 0xFFFFFFFFFFFF0000u64;
                cur_pc = 0x802D59F0;
            }
            0x802D59F0 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[9] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D59F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d59f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D59F8 => {
                cyc += 21;
                n.r[14] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) >> 16) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[13] = n.r[25] & n.r[10];
                n.r[14] = n.r[24] | n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.r[13] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[5] as u32);
                n.r[14] = n.r[13] & n.r[10];
                n.r[7] = n.r[25] | n.r[14];
                n.fpu_w(32, 18, 18);
                n.fpu_mtc1(16, n.r[7] as u32);
                n.w32(n.r[29] as u32, n.r[7] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D5A48;
            }
            0x802D5A48 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 16);
                cur_pc = 0x802D5A50;
            }
            0x802D5A50 => {
                cyc += 6;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(3, 18, 18, 0);
                n.fpu_s(3, 16, 16, 0);
                n.fpu_swc1(18, (n.r[9] as u32).wrapping_sub(0x8));
                let b_taken = n.r[4] != n.r[11];
                n.fpu_swc1(16, (n.r[9] as u32).wrapping_sub(0x4));
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D59F8; return; }
                    cur_pc = 0x802D59F8;
                } else {
                    cur_pc = 0x802D5A68;
                }
            }
            0x802D5A68 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[12];
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D59F0; return;
                } else {
                    cur_pc = 0x802D5A74;
                }
            }
            0x802D5A74 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5A80 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D5A9Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5a9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5A9C => {
                cyc += 14;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_swc1(4, n.r[4] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(6, (n.r[4] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(10, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_swc1(8, (n.r[4] as u32).wrapping_add(0x28));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5AD4 => {
                cyc += 4;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.fpu_mtc1(16, n.r[7] as u32);
                cur_pc = 0x802D5AE0;
            }
            0x802D5AE0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.r[5] = n.fpu_mfc1(12);
                n.r[6] = n.fpu_mfc1(14);
                n.r[7] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF802D5B00u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5A80; return;
            }
            0x802D5B00 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D5B0Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D5B0C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5b20(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5B20 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802D5B54u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            0x802D5B54 => {
                cyc += 16;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(1, 0, 4, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_s(1, 22, 8, 10);
                n.fpu_s(2, 8, 0, 0);
                n.fpu_s(6, 20, 0, 0);
                n.fpu_s(1, 24, 4, 6);
                n.fpu_s(2, 10, 22, 22);
                n.fpu_s(0, 4, 8, 10);
                n.fpu_s(2, 6, 24, 24);
                n.r[31] = 0xFFFFFFFF802D5B94u64;
                n.fpu_s(0, 12, 4, 6);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5b94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5B94 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFFBFF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 10, 0, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_d(3, 4, 8, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_d(32, 2, 4, 0);
                n.fpu_s(2, 20, 20, 2);
                n.fpu_s(2, 22, 22, 2);
                n.fpu_s(2, 24, 24, 2);
                n.fpu_s(2, 8, 6, 24);
                n.fpu_s(2, 4, 10, 22);
                n.fpu_s(1, 26, 8, 4);
                n.fpu_s(2, 8, 10, 20);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(2, 10, 4, 24);
                n.fpu_s(1, 28, 8, 10);
                n.fpu_s(2, 8, 4, 22);
                n.fpu_s(2, 10, 6, 20);
                n.fpu_s(1, 30, 8, 10);
                n.fpu_s(2, 4, 26, 26);
                n.fpu_s(2, 6, 28, 28);
                n.fpu_s(0, 8, 4, 6);
                n.fpu_s(2, 10, 30, 30);
                n.r[31] = 0xFFFFFFFF802D5C18u64;
                n.fpu_s(0, 12, 8, 10);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5C18 => {
                cyc += 33;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 6, 0, 0);
                n.fpu_d(3, 8, 4, 6);
                n.fpu_d(32, 14, 8, 0);
                n.fpu_s(2, 26, 26, 14);
                n.fpu_s(2, 28, 28, 14);
                n.fpu_s(2, 30, 30, 14);
                n.fpu_s(2, 10, 22, 30);
                n.fpu_s(2, 4, 24, 28);
                n.fpu_s(2, 6, 24, 26);
                n.fpu_s(2, 8, 20, 30);
                n.fpu_s(1, 2, 10, 4);
                n.fpu_s(2, 10, 20, 28);
                n.fpu_s(2, 4, 22, 26);
                n.fpu_swc1(2, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(1, 16, 6, 8);
                n.fpu_s(2, 6, 2, 2);
                n.fpu_s(2, 8, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(1, 18, 10, 4);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_s(0, 10, 6, 8);
                cur_pc = 0x802D5C98;
            }
            0x802D5C98 => {
                cyc += 3;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x70));
                n.r[31] = 0xFFFFFFFF802D5CA4u64;
                n.fpu_s(0, 12, 10, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5ca4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5CA4 => {
                cyc += 29;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(2, (n.r[1] as u32).wrapping_sub(0x25F0));
                n.r[1] = 0x40600000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 0, 0);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_mtc1(16, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = 0x80u64;
                n.fpu_d(32, 14, 10, 0);
                n.fpu_s(2, 6, 4, 14);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_s(2, 10, 8, 14);
                n.fpu_s(33, 8, 26, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(2, 6, 4, 14);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_d(2, 12, 8, 16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    cur_pc = 0x802D5D24;
                } else {
                    cur_pc = 0x802D5D18;
                }
            }
            0x802D5D18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    cur_pc = 0x802D5D24;
                } else {
                    cur_pc = 0x802D5D20;
                }
            }
            0x802D5D20 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                cur_pc = 0x802D5D24;
            }
            0x802D5D24 => {
                cyc += 10;
                n.fpu_s(33, 4, 28, 0);
                n.fpu_d(13, 10, 0, 0);
                n.fpu_d(2, 12, 4, 16);
                n.r[24] = n.fpu_mfc1(10);
                n.w8((n.r[5] as u32).wrapping_add(0x8), n.r[24] as u8);
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    n.cycles = cyc; n.pc = 0x802D5D58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D5D4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5d4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5D4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    cur_pc = 0x802D5D58;
                } else {
                    cur_pc = 0x802D5D54;
                }
            }
            0x802D5D54 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                cur_pc = 0x802D5D58;
            }
            0x802D5D58 => {
                cyc += 10;
                n.fpu_s(33, 8, 30, 0);
                n.fpu_d(13, 6, 0, 0);
                n.fpu_d(2, 12, 8, 16);
                n.r[9] = n.fpu_mfc1(6);
                n.w8((n.r[5] as u32).wrapping_add(0x9), n.r[9] as u8);
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    cur_pc = 0x802D5D8C;
                } else {
                    cur_pc = 0x802D5D80;
                }
            }
            0x802D5D80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    cur_pc = 0x802D5D8C;
                } else {
                    cur_pc = 0x802D5D88;
                }
            }
            0x802D5D88 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                cur_pc = 0x802D5D8C;
            }
            0x802D5D8C => {
                cyc += 11;
                n.fpu_d(13, 10, 0, 0);
                n.r[12] = n.fpu_mfc1(10);
                n.w8((n.r[5] as u32).wrapping_add(0xA), n.r[12] as u8);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(2, 12, 6, 16);
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    n.cycles = cyc; n.pc = 0x802D5DC4; return;
                } else {
                    cur_pc = 0x802D5DB8;
                }
            }
            0x802D5DB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D5DC4; return;
                } else {
                    cur_pc = 0x802D5DC0;
                }
            }
            0x802D5DC0 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802D5DC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5dc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5DC4 => {
                cyc += 11;
                n.fpu_d(13, 8, 0, 0);
                n.r[15] = n.fpu_mfc1(8);
                n.w8((n.r[5] as u32).wrapping_add(0x18), n.r[15] as u8);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 12, 4, 16);
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    cur_pc = 0x802D5DFC;
                } else {
                    cur_pc = 0x802D5DF0;
                }
            }
            0x802D5DF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    cur_pc = 0x802D5DFC;
                } else {
                    cur_pc = 0x802D5DF8;
                }
            }
            0x802D5DF8 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                cur_pc = 0x802D5DFC;
            }
            0x802D5DFC => {
                cyc += 11;
                n.fpu_d(13, 6, 0, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w8((n.r[5] as u32).wrapping_add(0x19), n.r[8] as u8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 12, 10, 16);
                n.fpu_d(60, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(6, 0, 2, 0);
                    n.cycles = cyc; n.pc = 0x802D5E34; return;
                } else {
                    cur_pc = 0x802D5E28;
                }
            }
            0x802D5E28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D5E34; return;
                } else {
                    cur_pc = 0x802D5E30;
                }
            }
            0x802D5E30 => {
                cyc += 2;
                n.fpu_d(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802D5E34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5e34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5E34 => {
                cyc += 32;
                n.fpu_d(13, 4, 0, 0);
                n.w8(n.r[5] as u32, 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x1), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x2), 0u64 as u8);
                n.r[11] = n.fpu_mfc1(4);
                n.w8((n.r[5] as u32).wrapping_add(0x3), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x4), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x5), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x6), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x7), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x10), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x11), n.r[2] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x12), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x13), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x14), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x15), n.r[2] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x16), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x17), 0u64 as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x1A), n.r[11] as u8);
                n.fpu_swc1(26, n.r[4] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(2, 6, 18, 26);
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(2, 8, 16, 28);
                n.fpu_lwc1(2, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_swc1(28, (n.r[4] as u32).wrapping_add(0x10));
                n.fpu_s(2, 4, 14, 30);
                n.fpu_swc1(30, (n.r[4] as u32).wrapping_add(0x20));
                cur_pc = 0x802D5EB0;
            }
            0x802D5EB0 => {
                cyc += 2;
                n.fpu_swc1(20, (n.r[4] as u32).wrapping_add(0x8));
                n.cycles = cyc; n.pc = 0x802D5EB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5eb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5EB4 => {
                cyc += 32;
                n.fpu_swc1(22, (n.r[4] as u32).wrapping_add(0x18));
                n.fpu_swc1(24, (n.r[4] as u32).wrapping_add(0x28));
                n.fpu_s(0, 10, 6, 8);
                n.fpu_swc1(0, (n.r[4] as u32).wrapping_add(0x4));
                n.fpu_swc1(12, (n.r[4] as u32).wrapping_add(0x14));
                n.fpu_swc1(2, (n.r[4] as u32).wrapping_add(0x24));
                n.fpu_s(0, 6, 10, 4);
                n.fpu_s(2, 10, 18, 0);
                n.fpu_mtc1(0, 0u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(2, 4, 16, 12);
                n.fpu_s(7, 8, 6, 0);
                n.fpu_swc1(8, (n.r[4] as u32).wrapping_add(0x30));
                n.fpu_s(2, 8, 14, 2);
                n.fpu_s(0, 6, 10, 4);
                n.fpu_s(0, 10, 6, 8);
                n.fpu_s(7, 4, 10, 0);
                n.fpu_swc1(4, (n.r[4] as u32).wrapping_add(0x34));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 8, 6, 20);
                n.fpu_s(2, 4, 10, 22);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_swc1(0, (n.r[4] as u32).wrapping_add(0xC));
                n.fpu_swc1(0, (n.r[4] as u32).wrapping_add(0x1C));
                n.fpu_swc1(0, (n.r[4] as u32).wrapping_add(0x2C));
                n.fpu_s(0, 6, 8, 4);
                n.fpu_s(2, 8, 10, 24);
                n.fpu_s(0, 4, 6, 8);
                n.fpu_mtc1(6, n.r[1] as u32);
                cur_pc = 0x802D5F30;
            }
            0x802D5F30 => {
                cyc += 2;
                n.fpu_s(7, 10, 4, 0);
                n.cycles = cyc; n.pc = 0x802D5F34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5f34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5F34 => {
                cyc += 11;
                n.fpu_swc1(6, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_swc1(10, (n.r[4] as u32).wrapping_add(0x38));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5F60 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_mtc1(12, n.r[6] as u32);
                n.fpu_mtc1(14, n.r[7] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA0));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x9C));
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[6] = n.fpu_mfc1(12);
                n.r[7] = n.fpu_mfc1(14);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF802D5FBCu64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D5B20; return;
            }
            0x802D5FBC => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D5FC8u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D5FC8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D5FE0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.fpu_s(4, 0, 12, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d5ff0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D5FF0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[16] as u32);
                n.r[16] = n.r[4];
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x18));
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802D6028u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

