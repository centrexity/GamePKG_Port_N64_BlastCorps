// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802DB030 {
            if v_pc < 0x802DA838 {
                if v_pc < 0x802DA438 {
                    if v_pc < 0x802DA268 {
                        if v_pc >= 0x802DA070 && v_pc <= 0x802DA114 { f_802da070(n); }
                        else                         if v_pc >= 0x802DA124 && v_pc <= 0x802DA1B0 { f_802da124(n); }
                        else                         if v_pc >= 0x802DA1C0 && v_pc <= 0x802DA258 { f_802da1c0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DA268 && v_pc <= 0x802DA2C0 { f_802da268(n); }
                        else                         if v_pc >= 0x802DA2F0 && v_pc <= 0x802DA34C { f_802da2f0(n); }
                        else                         if v_pc >= 0x802DA398 && v_pc <= 0x802DA41C { f_802da398(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DA630 {
                        if v_pc >= 0x802DA438 && v_pc <= 0x802DA4C4 { f_802da438(n); }
                        else                         if v_pc >= 0x802DA4D8 && v_pc <= 0x802DA574 { f_802da4d8(n); }
                        else                         if v_pc >= 0x802DA58C && v_pc <= 0x802DA628 { f_802da58c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DA630 && v_pc <= 0x802DA6D8 { f_802da630(n); }
                        else                         if v_pc >= 0x802DA6E0 && v_pc <= 0x802DA784 { f_802da6e0(n); }
                        else                         if v_pc >= 0x802DA794 && v_pc <= 0x802DA81C { f_802da794(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DAC34 {
                    if v_pc < 0x802DAA34 {
                        if v_pc >= 0x802DA838 && v_pc <= 0x802DA8BC { f_802da838(n); }
                        else                         if v_pc >= 0x802DA8CC && v_pc <= 0x802DA970 { f_802da8cc(n); }
                        else                         if v_pc >= 0x802DA984 && v_pc <= 0x802DA9FC { f_802da984(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DAA34 && v_pc <= 0x802DAAD0 { f_802daa34(n); }
                        else                         if v_pc >= 0x802DAAE0 && v_pc <= 0x802DAB60 { f_802daae0(n); }
                        else                         if v_pc >= 0x802DAB90 && v_pc <= 0x802DAC14 { f_802dab90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DADC8 {
                        if v_pc >= 0x802DAC34 && v_pc <= 0x802DACB4 { f_802dac34(n); }
                        else                         if v_pc >= 0x802DACC4 && v_pc <= 0x802DAD58 { f_802dacc4(n); }
                        else                         if v_pc >= 0x802DAD60 && v_pc <= 0x802DADC0 { f_802dad60(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DADC8 && v_pc <= 0x802DAE30 { f_802dadc8(n); }
                        else                         if v_pc >= 0x802DAE48 && v_pc <= 0x802DAED8 { f_802dae48(n); }
                        else                         if v_pc >= 0x802DAEF0 && v_pc <= 0x802DAF6C { f_802daef0(n); }
                        else                         if v_pc >= 0x802DAF7C && v_pc <= 0x802DB004 { f_802daf7c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802DB838 {
                if v_pc < 0x802DB404 {
                    if v_pc < 0x802DB21C {
                        if v_pc >= 0x802DB030 && v_pc <= 0x802DB0CC { f_802db030(n); }
                        else                         if v_pc >= 0x802DB0DC && v_pc <= 0x802DB158 { f_802db0dc(n); }
                        else                         if v_pc >= 0x802DB178 && v_pc <= 0x802DB20C { f_802db178(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DB21C && v_pc <= 0x802DB2A4 { f_802db21c(n); }
                        else                         if v_pc >= 0x802DB2C0 && v_pc <= 0x802DB35C { f_802db2c0(n); }
                        else                         if v_pc >= 0x802DB36C && v_pc <= 0x802DB3A0 { f_802db36c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DB5F0 {
                        if v_pc >= 0x802DB404 && v_pc <= 0x802DB4A0 { f_802db404(n); }
                        else                         if v_pc >= 0x802DB4B0 && v_pc <= 0x802DB528 { f_802db4b0(n); }
                        else                         if v_pc >= 0x802DB554 && v_pc <= 0x802DB5B4 { f_802db554(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DB5F0 && v_pc <= 0x802DB650 { f_802db5f0(n); }
                        else                         if v_pc >= 0x802DB678 && v_pc <= 0x802DB714 { f_802db678(n); }
                        else                         if v_pc >= 0x802DB730 && v_pc <= 0x802DB7B0 { f_802db730(n); }
                        else                         if v_pc >= 0x802DB7BC && v_pc <= 0x802DB834 { f_802db7bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DBC08 {
                    if v_pc < 0x802DBA2C {
                        if v_pc >= 0x802DB838 && v_pc <= 0x802DB8C0 { f_802db838(n); }
                        else                         if v_pc >= 0x802DB8D4 && v_pc <= 0x802DB938 { f_802db8d4(n); }
                        else                         if v_pc >= 0x802DB990 && v_pc <= 0x802DBA24 { f_802db990(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DBA2C && v_pc <= 0x802DBAC4 { f_802dba2c(n); }
                        else                         if v_pc >= 0x802DBAD4 && v_pc <= 0x802DBB34 { f_802dbad4(n); }
                        else                         if v_pc >= 0x802DBB70 && v_pc <= 0x802DBBBC { f_802dbb70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DBDD4 {
                        if v_pc >= 0x802DBC08 && v_pc <= 0x802DBCB0 { f_802dbc08(n); }
                        else                         if v_pc >= 0x802DBCBC && v_pc <= 0x802DBD44 { f_802dbcbc(n); }
                        else                         if v_pc >= 0x802DBD4C && v_pc <= 0x802DBDC4 { f_802dbd4c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DBDD4 && v_pc <= 0x802DBE50 { f_802dbdd4(n); }
                        else                         if v_pc >= 0x802DBE58 && v_pc <= 0x802DBEF8 { f_802dbe58(n); }
                        else                         if v_pc >= 0x802DBF04 && v_pc <= 0x802DBFB0 { f_802dbf04(n); }
                        else                         if v_pc >= 0x802DBFB8 && v_pc <= 0x802DBFFC { f_802dbfb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802DA070 || nxt > 0x802DBFFC { return; }
    }
}

pub fn f_802da070(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA070 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802DA07Cu64;
                n.r[4] = n.r[2];
                n.cycles = cyc; n.pc = 0x802DFC30; return;
            }
            0x802DA07C => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = 0x4Cu64;
                n.r[4] = 0u64;
                n.w32((n.r[22] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[5] = 0u64;
                n.r[6] = n.r[23];
                n.r[31] = 0xFFFFFFFF802DA0A0u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA0A0 => {
                cyc += 10;
                n.r[11] = 0x1u64;
                n.w32((n.r[22] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.w32((n.r[22] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[7] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA0C8u64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA0C8 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[22] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DA0D8u64;
                n.r[6] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DFCC8; return;
            }
            0x802DA0D8 => {
                cyc += 7;
                n.r[13] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[23];
                n.r[31] = 0xFFFFFFFF802DA0F4u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA0F4 => {
                cyc += 8;
                n.w32((n.r[22] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[7] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA114u64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA114 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[22] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DA124u64;
                n.r[6] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DFC74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA124 => {
                cyc += 5;
                n.r[15] = n.r8((n.r[30] as u32).wrapping_add(0x1C)) as u64;
                n.r[4] = n.r[22];
                n.r[6] = n.r[30];
                let b_taken = n.r[15] == 0u64;
                n.r[5] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802DA14C;
                } else {
                    cur_pc = 0x802DA138;
                }
            }
            0x802DA138 => {
                cyc += 3;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA144u64;
                n.r[7] = n.r[23];
                n.cycles = cyc; n.pc = 0x802E03B0; return;
            }
            0x802DA144 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[22] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    cur_pc = 0x802DA15C;
                } else {
                    cur_pc = 0x802DA14C;
                }
            }
            0x802DA14C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[22] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA158u64;
                n.r[6] = n.r32((n.r[22] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E0450; return;
            }
            0x802DA158 => {
                cyc += 2;
                n.w32((n.r[22] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802DA15C;
            }
            0x802DA15C => {
                cyc += 12;
                n.w32((n.r[22] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[22] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[22] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[22] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[22] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xDCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA18Cu64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA18C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[20] = 0u64;
                n.r[16] = n.r[2];
                let b_taken = (n.r[25] as i64) <= 0;
                n.r[5] = ((n.r[22] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA258; return;
                } else {
                    cur_pc = 0x802DA1A0;
                }
            }
            0x802DA1A0 => {
                cyc += 5;
                n.r[17] = ((n.r[2] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[18] = ((n.r[2] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[19] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[5] as u32);
                cur_pc = 0x802DA1B0;
            }
            0x802DA1B0 => {
                cyc += 4;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[21] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DA1C0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da1c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA1C0 => {
                cyc += 5;
                n.w32((n.r[16] as u32).wrapping_add(0x8), 0u32);
                n.r[5] = n.r32((n.r[22] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r[19];
                n.r[31] = 0xFFFFFFFF802DA1D4u64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802DFDA4; return;
            }
            0x802DA1D4 => {
                cyc += 4;
                n.r[4] = n.r[19];
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA1E4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802E05A0; return;
            }
            0x802DA1E4 => {
                cyc += 3;
                n.r[4] = n.r[18];
                n.r[31] = 0xFFFFFFFF802DA1F0u64;
                n.r[5] = n.r[23];
                n.cycles = cyc; n.pc = 0x802DFD1C; return;
            }
            0x802DA1F0 => {
                cyc += 4;
                n.r[4] = n.r[18];
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA200u64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802E10F0; return;
            }
            0x802DA200 => {
                cyc += 3;
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802DA20Cu64;
                n.r[5] = n.r[23];
                n.cycles = cyc; n.pc = 0x802DFE4C; return;
            }
            0x802DA20C => {
                cyc += 4;
                n.r[4] = n.r[17];
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA21Cu64;
                n.r[6] = n.r[18];
                n.cycles = cyc; n.pc = 0x802E1504; return;
            }
            0x802DA21C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[22] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802DA22Cu64;
                n.r[6] = n.r[17];
                n.cycles = cyc; n.pc = 0x802E1FD0; return;
            }
            0x802DA22C => {
                cyc += 10;
                n.r[8] = ((n.r[21] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[21] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.r[9] = n.r32((n.r[30] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA1B0; return;
                } else {
                    cur_pc = 0x802DA254;
                }
            }
            0x802DA254 => {
                cyc += 2;
                n.r[20] = 0u64;
                cur_pc = 0x802DA258;
            }
            0x802DA258 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA268u64;
                n.r[6] = n.r32((n.r[22] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E20E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da268(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA268 => {
                cyc += 7;
                n.r[7] = n.r32((n.r[30] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0x1Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA284u64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DA284 => {
                cyc += 5;
                n.w32((n.r[22] as u32).wrapping_add(0x2C), 0u32);
                n.r[11] = n.r32((n.r[30] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r[2];
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.w32((n.r[22] as u32).wrapping_add(0x28), n.r[23] as u32);
                    cur_pc = 0x802DA2C0;
                } else {
                    cur_pc = 0x802DA298;
                }
            }
            0x802DA298 => {
                cyc += 2;
                n.r[12] = n.r32((n.r[22] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x802DA29C;
            }
            0x802DA29C => {
                cyc += 8;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[12] as u32);
                n.w32((n.r[22] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[13] = n.r32((n.r[30] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[12] = n.r32((n.r[22] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DA29C; return; }
                    cur_pc = 0x802DA29C;
                } else {
                    cur_pc = 0x802DA2BC;
                }
            }
            0x802DA2BC => {
                cyc += 2;
                n.w32((n.r[22] as u32).wrapping_add(0x28), n.r[23] as u32);
                cur_pc = 0x802DA2C0;
            }
            0x802DA2C0 => {
                cyc += 12;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da2f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA2F0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65A0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                if b_taken {
                    cur_pc = 0x802DA324;
                } else {
                    cur_pc = 0x802DA31C;
                }
            }
            0x802DA31C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA3E0; return;
                } else {
                    cur_pc = 0x802DA324;
                }
            }
            0x802DA324 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802DA340;
                } else {
                    cur_pc = 0x802DA330;
                }
            }
            0x802DA330 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xBu64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[25] as u32, n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x802DA34C;
                } else {
                    cur_pc = 0x802DA340;
                }
            }
            0x802DA340 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = 0xCu64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                cur_pc = 0x802DA34C;
            }
            0x802DA34C => {
                cyc += 19;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w8((n.r[11] as u32).wrapping_add(0x2), n.r[10] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA3BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DA398; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da398(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA398 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA3A0u64;
                n.cycles = cyc; n.pc = 0x802E22F0; return;
            }
            0x802DA3A0 => {
                cyc += 5;
                n.r[17] = n.r[2];
                n.r[4] = n.r[17];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA3B4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802E21A0; return;
            }
            0x802DA3B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    cur_pc = 0x802DA3DC;
                } else {
                    cur_pc = 0x802DA3BC;
                }
            }
            0x802DA3BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA3C4u64;
                n.cycles = cyc; n.pc = 0x802E22F0; return;
            }
            0x802DA3C4 => {
                cyc += 5;
                n.r[17] = n.r[2];
                n.r[4] = n.r[17];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA3D8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DA3D8 => {
                cyc += 2;
                n.r[16] = n.r[2];
                cur_pc = 0x802DA3DC;
            }
            0x802DA3DC => {
                cyc += 2;
                n.r[2] = n.r[16];
                cur_pc = 0x802DA3E0;
            }
            0x802DA3E0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA400 => {
                cyc += 7;
                n.fpu_d(9, 4, 12, 0);
                n.r[2] = n.fpu_dmfc1(4);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA41C => {
                cyc += 7;
                n.fpu_s(9, 4, 12, 0);
                n.r[2] = n.fpu_dmfc1(4);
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

pub fn f_802da438(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA438 => {
                cyc += 11;
                n.r[14] = n.fpu_cfc1(31);
                n.r[2] = 0x1u64;
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(37, 4, 12, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[1] = n.r[2] & 0x4u64;
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x43E00000u64;
                if b_taken {
                    cur_pc = 0x802DA4B4;
                } else {
                    cur_pc = 0x802DA464;
                }
            }
            0x802DA464 => {
                cyc += 13;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[2] = 0x1u64;
                n.fpu_d(1, 4, 12, 4);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(37, 4, 4, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[1] = n.r[2] & 0x4u64;
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802DA4AC;
                } else {
                    cur_pc = 0x802DA498;
                }
            }
            0x802DA498 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r64((n.r[15] as u32).wrapping_sub(0x2250));
                n.r[2] = n.fpu_dmfc1(4);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[2] | n.r[15];
                if b_taken {
                    cur_pc = 0x802DA4C4;
                } else {
                    cur_pc = 0x802DA4AC;
                }
            }
            0x802DA4AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DA4C4;
                } else {
                    cur_pc = 0x802DA4B4;
                }
            }
            0x802DA4B4 => {
                cyc += 4;
                n.r[2] = n.fpu_dmfc1(4);
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DA4AC; return; }
                    cur_pc = 0x802DA4AC;
                } else {
                    cur_pc = 0x802DA4C4;
                }
            }
            0x802DA4C4 => {
                cyc += 5;
                n.fpu_ctc1(31, n.r[14] as u32);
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

pub fn f_802da4d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA4D8 => {
                cyc += 11;
                n.r[14] = n.fpu_cfc1(31);
                n.r[2] = 0x1u64;
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_s(37, 4, 12, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[1] = n.r[2] & 0x4u64;
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x5F000000u64;
                if b_taken {
                    cur_pc = 0x802DA550;
                } else {
                    cur_pc = 0x802DA504;
                }
            }
            0x802DA504 => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[2] = 0x1u64;
                n.fpu_s(1, 4, 12, 4);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_s(37, 4, 4, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[1] = n.r[2] & 0x4u64;
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802DA548;
                } else {
                    cur_pc = 0x802DA534;
                }
            }
            0x802DA534 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r64((n.r[15] as u32).wrapping_sub(0x2248));
                n.r[2] = n.fpu_dmfc1(4);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[2] | n.r[15];
                if b_taken {
                    cur_pc = 0x802DA560;
                } else {
                    cur_pc = 0x802DA548;
                }
            }
            0x802DA548 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DA560;
                } else {
                    cur_pc = 0x802DA550;
                }
            }
            0x802DA550 => {
                cyc += 4;
                n.r[2] = n.fpu_dmfc1(4);
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DA548; return; }
                    cur_pc = 0x802DA548;
                } else {
                    cur_pc = 0x802DA560;
                }
            }
            0x802DA560 => {
                cyc += 5;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA574 => {
                cyc += 6;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.r[14] = n.r64(n.r[29] as u32);
                n.fpu_dmtc1(4, n.r[14]);
                let j_tgt = n.r[31] as u32;
                n.fpu_l(33, 0, 4);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da58c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA58C => {
                cyc += 6;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.r[14] = n.r64(n.r[29] as u32);
                n.fpu_dmtc1(4, n.r[14]);
                let j_tgt = n.r[31] as u32;
                n.fpu_l(32, 0, 4);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA5A4 => {
                cyc += 6;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.r[14] = n.r64(n.r[29] as u32);
                n.fpu_dmtc1(4, n.r[14]);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_l(33, 0, 4);
                if b_taken {
                    cur_pc = 0x802DA5D0;
                } else {
                    cur_pc = 0x802DA5BC;
                }
            }
            0x802DA5BC => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(0, 0, 0, 6);
                cur_pc = 0x802DA5D0;
            }
            0x802DA5D0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA5D8 => {
                cyc += 6;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.r[14] = n.r64(n.r[29] as u32);
                n.fpu_dmtc1(4, n.r[14]);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_l(32, 0, 4);
                if b_taken {
                    cur_pc = 0x802DA600;
                } else {
                    cur_pc = 0x802DA5F0;
                }
            }
            0x802DA5F0 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 0, 0, 6);
                cur_pc = 0x802DA600;
            }
            0x802DA600 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA610 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E50)) as i32 as i64 as u64;
                cur_pc = 0x802DA618;
            }
            0x802DA618 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA784; return;
                } else {
                    cur_pc = 0x802DA628;
                }
            }
            0x802DA628 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA630u64;
                n.cycles = cyc; n.pc = 0x802DC6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da630(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA630 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF138)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF120)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA648u64;
                n.r[6] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802DA648 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[15] = 0xDu64;
                n.w16((n.r[1] as u32).wrapping_sub(0xEB0), n.r[15] as u16);
                n.w8((n.r[1] as u32).wrapping_sub(0xEAE), 0u64 as u8);
                n.w32((n.r[1] as u32).wrapping_sub(0xEAC), 0u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[24] = 0xEu64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xE98), n.r[24] as u16);
                n.w8((n.r[1] as u32).wrapping_sub(0xE96), 0u64 as u8);
                n.w32((n.r[1] as u32).wrapping_sub(0xE94), 0u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF150)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF120)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA688u64;
                n.r[4] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x802DA688 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF168)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF120)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA6A0u64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x802DA6A0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF802DA6B0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802DC470; return;
            }
            0x802DA6B0 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DA6D8;
                } else {
                    cur_pc = 0x802DA6C8;
                }
            }
            0x802DA6C8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA6D8u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x802D46E0; return;
            }
            0x802DA6D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA6E0u64;
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da6e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA6E0 => {
                cyc += 27;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF120)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDF70)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E50), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E54), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E58), n.r[12] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E5C), n.r[12] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE120)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E60), 0u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E64), 0u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x6E50)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFA794)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = n.r[11];
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA74Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x802DA74C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA754u64;
                n.cycles = cyc; n.pc = 0x802D98D0; return;
            }
            0x802DA754 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802DA760u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDF70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802DA760 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA768u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DA768 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802DA784;
                } else {
                    cur_pc = 0x802DA778;
                }
            }
            0x802DA778 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802DA784u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D46E0; return;
            }
            0x802DA784 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da794(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA794 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[31] = 0xFFFFFFFF802DA7B0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.cycles = cyc; n.pc = 0x802E2320; return;
            }
            0x802DA7B0 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[15] != 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xE84), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x802DA7D4;
                } else {
                    cur_pc = 0x802DA7C8;
                }
            }
            0x802DA7C8 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xE84), n.r[24] as u16);
                cur_pc = 0x802DA7D4;
            }
            0x802DA7D4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                cur_pc = 0x802DA7DC;
            }
            0x802DA7DC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA7F0u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DA7F0 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xDu64;
                n.r[16] = n.r16(n.r[9] as u32) as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    cur_pc = 0x802DA814;
                } else {
                    cur_pc = 0x802DA804;
                }
            }
            0x802DA804 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA924; return;
                } else {
                    cur_pc = 0x802DA80C;
                }
            }
            0x802DA80C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DA7DC; return; }
                    cur_pc = 0x802DA7DC;
                } else {
                    cur_pc = 0x802DA814;
                }
            }
            0x802DA814 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA81Cu64;
                n.cycles = cyc; n.pc = 0x802DF8A0; return;
            }
            0x802DA81C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0xE84)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFFFu64;
                let b_taken = n.r[12] != 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xE84), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DA838; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA838 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA840u64;
                n.cycles = cyc; n.pc = 0x802E2320; return;
            }
            0x802DA840 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DA864;
                } else {
                    cur_pc = 0x802DA854;
                }
            }
            0x802DA854 => {
                cyc += 4;
                n.r[4] = n.r[14];
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA864u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DA864 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xE84), n.r[24] as u16);
                cur_pc = 0x802DA874;
            }
            0x802DA874 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0xCE4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE4), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802DA8BC;
                } else {
                    cur_pc = 0x802DA890;
                }
            }
            0x802DA890 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA898u64;
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x802DA898 => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r[10];
                n.w32((n.r[1] as u32).wrapping_sub(0xCEC), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x802DA8BC;
            }
            0x802DA8BC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0xCE8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA8CCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da8cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA8CC => {
                cyc += 22;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE8), n.r[2] as u32);
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0xCE8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[24];
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0xCF0)) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[1] = if n.r[13] < n.r[11] { 1 } else { 0 };
                n.r[12] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCEC), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA7DC; return;
                } else {
                    cur_pc = 0x802DA924;
                }
            }
            0x802DA924 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DA92Cu64;
                n.cycles = cyc; n.pc = 0x802DC77C; return;
            }
            0x802DA92C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DA7DC; return;
                } else {
                    cur_pc = 0x802DA934;
                }
            }
            0x802DA934 => {
                cyc += 12;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA970 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DA984u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802da984(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DA984 => {
                cyc += 16;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[16] = n.r[2];
                n.w16(n.r[25] as u32, n.r[24] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[4] = n.r[16];
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DA9C4u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DA9C4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DA9E0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DA9FCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802DA9FC => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF180)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DAA34u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802daa34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAA34 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAA50 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DAA6Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802DAA6C => {
                cyc += 15;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.w32((n.r[25] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAAA8u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DAAA8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAAC0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4100000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAAD0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAAE0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802daae0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAAE0 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E30)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAAFCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DAAFC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAB10 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAB20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802DAB20 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAB3Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DAB3C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAB50 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAB60u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802DAB60 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[24] as u32) as u64;
                n.r[8] = n.r[25] | 0x10u64;
                n.w16(n.r[24] as u32, n.r[8] as u16);
                n.r[31] = 0xFFFFFFFF802DAB90u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dab90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAB90 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DABA0 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.w32(n.r[14] as u32, 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802DABF0;
                } else {
                    cur_pc = 0x802DABE8;
                }
            }
            0x802DABE8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAC00;
                } else {
                    cur_pc = 0x802DABF0;
                }
            }
            0x802DABF0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x14), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802DAC14;
                } else {
                    cur_pc = 0x802DAC00;
                }
            }
            0x802DAC00 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x14), n.r[13] as u32);
                cur_pc = 0x802DAC14;
            }
            0x802DAC14 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF802DAC34u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC968; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dac34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAC34 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[9];
                if b_taken {
                    cur_pc = 0x802DAC60;
                } else {
                    cur_pc = 0x802DAC54;
                }
            }
            0x802DAC54 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAC60u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC8F4; return;
            }
            0x802DAC60 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAC80 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAC90u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802E2330; return;
            }
            0x802DAC90 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x100u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802DACB0;
                } else {
                    cur_pc = 0x802DACA4;
                }
            }
            0x802DACA4 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802DACB4;
                } else {
                    cur_pc = 0x802DACB0;
                }
            }
            0x802DACB0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x802DACB4;
            }
            0x802DACB4 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0x80u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DACEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DACC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dacc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DACC4 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFDu64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r[10] | n.r[11];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                cur_pc = 0x802DACEC;
            }
            0x802DACEC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAD00 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF200)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[5] = n.r[14];
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAD28u64;
                n.r[6] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802E2340; return;
            }
            0x802DAD28 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAD48;
                } else {
                    cur_pc = 0x802DAD38;
                }
            }
            0x802DAD38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAD40u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DAD40 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x10), n.r[2] as u32);
                cur_pc = 0x802DAD48;
            }
            0x802DAD48 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DAD68; return;
                } else {
                    cur_pc = 0x802DAD58;
                }
            }
            0x802DAD58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAD60u64;
                n.r[4] = n.r[9];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dad60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAD60 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x18), n.r[2] as u32);
                cur_pc = 0x802DAD68;
            }
            0x802DAD68 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAD88;
                } else {
                    cur_pc = 0x802DAD78;
                }
            }
            0x802DAD78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAD80u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DAD80 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x20), n.r[2] as u32);
                cur_pc = 0x802DAD88;
            }
            0x802DAD88 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802DADA8;
                } else {
                    cur_pc = 0x802DAD98;
                }
            }
            0x802DAD98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DADA0u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DADA0 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x28), n.r[2] as u32);
                cur_pc = 0x802DADA8;
            }
            0x802DADA8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DADC8; return;
                } else {
                    cur_pc = 0x802DADB8;
                }
            }
            0x802DADB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DADC0u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DADC0 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802DADC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dadc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DADC8 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802DADE8;
                } else {
                    cur_pc = 0x802DADD8;
                }
            }
            0x802DADD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DADE0u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DADE0 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x30), n.r[2] as u32);
                cur_pc = 0x802DADE8;
            }
            0x802DADE8 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAE08;
                } else {
                    cur_pc = 0x802DADF8;
                }
            }
            0x802DADF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAE00u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DAE00 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x38), n.r[2] as u32);
                cur_pc = 0x802DAE08;
            }
            0x802DAE08 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAE1C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DAE30u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAD00; return;
            }
            0x802DAE30 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DAE70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DAE48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dae48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAE48 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.w32((n.r[14] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x802DAE70;
            }
            0x802DAE70 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAE7Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802DAE7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAE84u64;
                n.r[4] = 0x2B00u64;
                n.cycles = cyc; n.pc = 0x802E2650; return;
            }
            0x802DAE84 => {
                cyc += 3;
                n.r[4] = 0x4000000u64;
                n.r[31] = 0xFFFFFFFF802DAE90u64;
                n.r[4] = n.r[4] | 0x1000u64;
                n.cycles = cyc; n.pc = 0x802E2660; return;
            }
            0x802DAE90 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DAEB4;
                } else {
                    cur_pc = 0x802DAE9C;
                }
            }
            0x802DAE9C => {
                cyc += 3;
                n.r[4] = 0x4000000u64;
                n.r[31] = 0xFFFFFFFF802DAEA8u64;
                n.r[4] = n.r[4] | 0x1000u64;
                n.cycles = cyc; n.pc = 0x802E2660; return;
            }
            0x802DAEA8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DAE9C; return; }
                    cur_pc = 0x802DAE9C;
                } else {
                    cur_pc = 0x802DAEB4;
                }
            }
            0x802DAEB4 => {
                cyc += 6;
                n.r[5] = 0x4000000u64;
                n.r[5] = n.r[5] | 0xFC0u64;
                n.r[4] = 0x1u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAECCu64;
                n.r[7] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802E26A0; return;
            }
            0x802DAECC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DAEFC; return;
                } else {
                    cur_pc = 0x802DAED8;
                }
            }
            0x802DAED8 => {
                cyc += 6;
                n.r[5] = 0x4000000u64;
                n.r[5] = n.r[5] | 0xFC0u64;
                n.r[4] = 0x1u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAEF0u64;
                n.r[7] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802E26A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802daef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAEF0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DAED8; return;
                } else {
                    cur_pc = 0x802DAEFC;
                }
            }
            0x802DAEFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAF04u64;
                n.cycles = cyc; n.pc = 0x802E2730; return;
            }
            0x802DAF04 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAF1C;
                } else {
                    cur_pc = 0x802DAF0C;
                }
            }
            0x802DAF0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAF14u64;
                n.cycles = cyc; n.pc = 0x802E2730; return;
            }
            0x802DAF14 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DAF0C; return; }
                    cur_pc = 0x802DAF0C;
                } else {
                    cur_pc = 0x802DAF1C;
                }
            }
            0x802DAF1C => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x4000000u64;
                n.r[5] = n.r[5] | 0x1000u64;
                n.r[4] = 0x1u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAF38u64;
                n.r[7] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E26A0; return;
            }
            0x802DAF38 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DAF6C;
                } else {
                    cur_pc = 0x802DAF44;
                }
            }
            0x802DAF44 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x4000000u64;
                n.r[5] = n.r[5] | 0x1000u64;
                n.r[4] = 0x1u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DAF60u64;
                n.r[7] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E26A0; return;
            }
            0x802DAF60 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DAF44; return; }
                    cur_pc = 0x802DAF44;
                } else {
                    cur_pc = 0x802DAF6C;
                }
            }
            0x802DAF6C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802daf7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DAF7C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAF8Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802E2730; return;
            }
            0x802DAF8C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802DAFA4;
                } else {
                    cur_pc = 0x802DAF94;
                }
            }
            0x802DAF94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAF9Cu64;
                n.cycles = cyc; n.pc = 0x802E2730; return;
            }
            0x802DAF9C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DAF94; return; }
                    cur_pc = 0x802DAF94;
                } else {
                    cur_pc = 0x802DAFA4;
                }
            }
            0x802DAFA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DAFACu64;
                n.r[4] = 0x125u64;
                n.cycles = cyc; n.pc = 0x802E2650; return;
            }
            0x802DAFAC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAFC0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DAFD0u64;
                n.r[4] = 0x400u64;
                n.cycles = cyc; n.pc = 0x802E2650; return;
            }
            0x802DAFD0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DAFE0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.r[5] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802DB004u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D59C8; return;
            }
            0x802DB004 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF802DB030u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db030(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB030 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB040 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[5] as u32);
                n.r[5] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DB060u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D59C8; return;
            }
            0x802DB060 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB06Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D59C8; return;
            }
            0x802DB06C => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB07Cu64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802DB07C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB088u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802DB088 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB0A0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7730)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[6] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), 0u32);
                if b_taken {
                    cur_pc = 0x802DB0CC;
                } else {
                    cur_pc = 0x802DB0C4;
                }
            }
            0x802DB0C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB28C; return;
                } else {
                    cur_pc = 0x802DB0CC;
                }
            }
            0x802DB0CC => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF802DB0DCu64;
                n.w32((n.r[1] as u32).wrapping_add(0x7730), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db0dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB0DC => {
                cyc += 10;
                n.r[5] = 0x70000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[3] as u32);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x6594)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x6590)) as i32 as i64 as u64;
                n.r[5] = n.r[5] | 0xA120u64;
                n.r[31] = 0xFFFFFFFF802DB104u64;
                n.r[4] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x802DB104 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[7] = 0xF0000u64;
                n.r[7] = n.r[7] | 0x4240u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB124u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802DB124 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = if n.r[2] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[24] < n.r[2] { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB1F8; return;
                } else {
                    cur_pc = 0x802DB138;
                }
            }
            0x802DB138 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[25] < n.r[3] { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DB148;
                } else {
                    cur_pc = 0x802DB140;
                }
            }
            0x802DB140 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB1F8; return;
                } else {
                    cur_pc = 0x802DB148;
                }
            }
            0x802DB148 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB158u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802DB158 => {
                cyc += 8;
                n.r[5] = 0x70000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x6594)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x6590)) as i32 as i64 as u64;
                n.r[5] = n.r[5] | 0xA120u64;
                n.r[31] = 0xFFFFFFFF802DB178u64;
                n.r[4] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db178(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB178 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[7] = 0xF0000u64;
                n.r[7] = n.r[7] | 0x4240u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB198u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802DB198 => {
                cyc += 20;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x0u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[11] { 1 } else { 0 };
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB1E8u64;
                n.r[7] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DABA0; return;
            }
            0x802DB1E8 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB1F8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DB1F8 => {
                cyc += 5;
                n.r[24] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD7F), n.r[24] as u8);
                n.r[31] = 0xFFFFFFFF802DB20Cu64;
                n.r[4] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DB36C; return;
            }
            0x802DB20C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB21Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db21c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB21C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB230u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DB230 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB240u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802DB240 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB254u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DB254 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB260u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB29C; return;
            }
            0x802DB260 => {
                cyc += 4;
                n.r[25] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802DB270u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x802E2810; return;
            }
            0x802DB270 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF2C0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB288u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802DB288 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                cur_pc = 0x802DB28C;
            }
            0x802DB28C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB29C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xD7F)) as u64;
                cur_pc = 0x802DB2A4;
            }
            0x802DB2A4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB35C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB2C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db2c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB2C0 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[25] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[25] as u32).wrapping_add(0x3));
                n.w32(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = n.lwl(n.r[9], (n.r[25] as u32).wrapping_add(0x4));
                n.r[9] = n.lwr(n.r[9], (n.r[25] as u32).wrapping_add(0x7));
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xE)) as u64;
                n.r[11] = n.r[10] & 0xC0u64;
                n.r[12] = ((n.r[11] as i32) >> 4) as i64 as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x3), n.r[12] as u8);
                n.r[13] = n.r8((n.r[5] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802DB330;
                } else {
                    cur_pc = 0x802DB2FC;
                }
            }
            0x802DB2FC => {
                cyc += 14;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x10)) as u64;
                n.r[11] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = n.r[15] | n.r[8];
                n.w16(n.r[5] as u32, n.r[24] as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x12)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x2), n.r[25] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[12] = ((n.r[11] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = n.r[9] | n.r[12];
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[13] as u8);
                cur_pc = 0x802DB330;
            }
            0x802DB330 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB2C0; return; }
                    cur_pc = 0x802DB2C0;
                } else {
                    cur_pc = 0x802DB35C;
                }
            }
            0x802DB35C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[4] as u32, n.r[11] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db36c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB36C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32(n.r[29] as u32, 0u32);
                cur_pc = 0x802DB378;
            }
            0x802DB378 => {
                cyc += 10;
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xDC0), 0u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32(n.r[29] as u32, n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB378; return; }
                    cur_pc = 0x802DB378;
                } else {
                    cur_pc = 0x802DB3A0;
                }
            }
            0x802DB3A0 => {
                cyc += 25;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0x1u64;
                n.r[12] = 0x3u64;
                n.r[13] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD84), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x6), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[4] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x8), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x9), n.r[14] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xA), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[24] as u8);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB44C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB404; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db404(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB404 => {
                cyc += 18;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.swl(n.r[8] as u32, n.r[1] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x7), n.r[11] as u32);
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB404; return; }
                    cur_pc = 0x802DB404;
                } else {
                    cur_pc = 0x802DB44C;
                }
            }
            0x802DB44C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFEu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[10] as u32, n.r[25] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB460 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DB474u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x802DB474 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[1] = if (n.r[14] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DB494;
                } else {
                    cur_pc = 0x802DB484;
                }
            }
            0x802DB484 => {
                cyc += 4;
                n.r[15] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD7F), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802DB4A0;
                } else {
                    cur_pc = 0x802DB494;
                }
            }
            0x802DB494 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD7F), n.r[24] as u8);
                cur_pc = 0x802DB4A0;
            }
            0x802DB4A0 => {
                cyc += 4;
                n.r[25] = 0xFEu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802DB4B0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db4b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB4B0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB4D0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DB4E4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x802DB4E4 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0xD80)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802DB524;
                } else {
                    cur_pc = 0x802DB4F8;
                }
            }
            0x802DB4F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DB500u64;
                n.cycles = cyc; n.pc = 0x802DB63C; return;
            }
            0x802DB500 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB510u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802DB510 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DB524u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DB524 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x802DB528;
            }
            0x802DB528 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0xDC0), n.r[15] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB528; return; }
                    cur_pc = 0x802DB528;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB554; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB554 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD84), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB56Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802DB56C => {
                cyc += 5;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802DB580u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x802DB580 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB594 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802DB5A0;
            }
            0x802DB5A0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[14] as u32);
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB634; return;
                } else {
                    cur_pc = 0x802DB5B4;
                }
            }
            0x802DB5B4 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[25] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[25] as u32).wrapping_add(0x3));
                n.w32(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = n.lwl(n.r[9], (n.r[25] as u32).wrapping_add(0x4));
                n.r[9] = n.lwr(n.r[9], (n.r[25] as u32).wrapping_add(0x7));
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x6)) as u64;
                n.r[11] = n.r[10] & 0xC0u64;
                n.r[12] = ((n.r[11] as i32) >> 4) as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x4), n.r[12] as u8);
                n.r[13] = n.r8((n.r[4] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB608; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB5F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db5f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB5F0 => {
                cyc += 7;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x8)) as u64;
                n.w16(n.r[4] as u32, n.r[14] as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xA)) as i8 as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x2), n.r[15] as u8);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xB)) as i8 as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x3), n.r[8] as u8);
                cur_pc = 0x802DB608;
            }
            0x802DB608 => {
                cyc += 11;
                n.r[24] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32(n.r[29] as u32, n.r[25] as u32);
                let b_taken = n.r[1] != 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB5B4; return;
                } else {
                    cur_pc = 0x802DB634;
                }
            }
            0x802DB634 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB63C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.w32(n.r[29] as u32, 0u32);
                cur_pc = 0x802DB650;
            }
            0x802DB650 => {
                cyc += 10;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xDC0), 0u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32(n.r[29] as u32, n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB650; return; }
                    cur_pc = 0x802DB650;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB678; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB678 => {
                cyc += 21;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0x1u64;
                n.r[12] = 0x4u64;
                n.r[13] = 0x1u64;
                n.r[14] = 0xFFFFu64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD84), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x6), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[13] as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x8), n.r[14] as u16);
                n.w8((n.r[29] as u32).wrapping_add(0xA), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[24] as u8);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    cur_pc = 0x802DB714;
                } else {
                    cur_pc = 0x802DB6CC;
                }
            }
            0x802DB6CC => {
                cyc += 18;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.swl(n.r[8] as u32, n.r[1] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x7), n.r[11] as u32);
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB6CC; return; }
                    cur_pc = 0x802DB6CC;
                } else {
                    cur_pc = 0x802DB714;
                }
            }
            0x802DB714 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFEu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[10] as u32, n.r[25] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB730 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DB778;
                } else {
                    cur_pc = 0x802DB738;
                }
            }
            0x802DB738 => {
                cyc += 4;
                n.r[11] = 0x4000u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DB780;
                } else {
                    cur_pc = 0x802DB748;
                }
            }
            0x802DB748 => {
                cyc += 5;
                n.r[8] = n.r[4];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DB778;
                } else {
                    cur_pc = 0x802DB75C;
                }
            }
            0x802DB75C => {
                cyc += 4;
                n.r[10] = n.r[8] & 0x1Fu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802DB768;
            }
            0x802DB768 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB768; return; }
                    cur_pc = 0x802DB768;
                } else {
                    cur_pc = 0x802DB778;
                }
            }
            0x802DB778 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB780 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                cur_pc = 0x802DB78C;
            }
            0x802DB78C => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB78C; return; }
                    cur_pc = 0x802DB78C;
                } else {
                    cur_pc = 0x802DB79C;
                }
            }
            0x802DB79C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB7B0 => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[3] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB82C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DB7BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db7bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB7BC => {
                cyc += 3;
                n.r[3] = n.r[3] & 0x3u64;
                let b_taken = n.r[3] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DB7D0;
                } else {
                    cur_pc = 0x802DB7C8;
                }
            }
            0x802DB7C8 => {
                cyc += 3;
                n.swl(n.r[4] as u32, 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802DB7D0;
            }
            0x802DB7D0 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFFFFE0u64;
                n.r[7] = n.r[5] & n.r[1];
                let b_taken = n.r[7] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DB80C;
                } else {
                    cur_pc = 0x802DB7E0;
                }
            }
            0x802DB7E0 => {
                cyc += 2;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802DB7E4;
            }
            0x802DB7E4 => {
                cyc += 10;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x1C), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x18), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x14), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x10), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0xC), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x8), 0u32);
                let b_taken = n.r[4] != n.r[7];
                n.w32((n.r[4] as u32).wrapping_sub(0x4), 0u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB7E4; return; }
                    cur_pc = 0x802DB7E4;
                } else {
                    cur_pc = 0x802DB80C;
                }
            }
            0x802DB80C => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[7] = n.r[5] & n.r[1];
                let b_taken = n.r[7] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DB82C;
                } else {
                    cur_pc = 0x802DB81C;
                }
            }
            0x802DB81C => {
                cyc += 2;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802DB820;
            }
            0x802DB820 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[7];
                n.w32((n.r[4] as u32).wrapping_sub(0x4), 0u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB820; return; }
                    cur_pc = 0x802DB820;
                } else {
                    cur_pc = 0x802DB82C;
                }
            }
            0x802DB82C => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DB844; return;
                } else {
                    cur_pc = 0x802DB834;
                }
            }
            0x802DB834 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB838 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[5];
                n.w8((n.r[4] as u32).wrapping_sub(0x1), 0u64 as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DB838; return; }
                    cur_pc = 0x802DB838;
                } else {
                    cur_pc = 0x802DB844;
                }
            }
            0x802DB844 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB850 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DB864u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x802DB864 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0xD80)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DB8A0;
                } else {
                    cur_pc = 0x802DB874;
                }
            }
            0x802DB874 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DB87Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802DB36C; return;
            }
            0x802DB87C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB88Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802DB88C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DB8A0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DB8A0 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB8B0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802DB8B0 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802DB8C0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x802DB8C0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db8d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB8D4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DB8ECu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB29C; return;
            }
            0x802DB8EC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB900 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_lwc1(2, n.r[4] as u32);
                n.fpu_lwc1(14, n.r[5] as u32);
                n.fpu_lwc1(0, n.r[6] as u32);
                n.fpu_s(2, 4, 2, 2);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.fpu_s(2, 6, 14, 14);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.fpu_s(2, 10, 0, 0);
                n.fpu_s(0, 8, 4, 6);
                n.r[31] = 0xFFFFFFFF802DB938u64;
                n.fpu_s(0, 12, 10, 8);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x802DB938 => {
                cyc += 19;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_s(3, 2, 16, 0);
                n.fpu_lwc1(18, n.r[4] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 18, 2);
                n.fpu_swc1(4, n.r[4] as u32);
                n.fpu_lwc1(6, n.r[5] as u32);
                n.fpu_s(2, 10, 6, 2);
                n.fpu_swc1(10, n.r[5] as u32);
                n.fpu_lwc1(8, n.r[6] as u32);
                n.fpu_s(2, 16, 8, 2);
                n.fpu_swc1(16, n.r[6] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802db990(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DB990 => {
                cyc += 4;
                n.cop0_w32(12, n.r[4] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB9A0 => {
                cyc += 3;
                n.r[2] = n.cop0_r32(12, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB9B0 => {
                cyc += 4;
                n.r[2] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[4] as u32);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DB9C0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DB9D4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802E28D0; return;
            }
            0x802DB9D4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802DB9E4;
                } else {
                    cur_pc = 0x802DB9DC;
                }
            }
            0x802DB9DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DBA00;
                } else {
                    cur_pc = 0x802DB9E4;
                }
            }
            0x802DB9E4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                cur_pc = 0x802DBA00;
            }
            0x802DBA00 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DBA10 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DBA24u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802E28D0; return;
            }
            0x802DBA24 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBA34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DBA2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dba2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBA2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DBA4C;
                } else {
                    cur_pc = 0x802DBA34;
                }
            }
            0x802DBA34 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[2] = 0u64;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                cur_pc = 0x802DBA4C;
            }
            0x802DBA4C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DBA60 => {
                cyc += 4;
                n.r[26] = 0xFFFFFFFF802E0000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0xFFFFBA70)) as i32 as i64 as u64;
                let j_tgt = n.r[26] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DBA70 => {
                cyc += 17;
                n.r[26] = 0xFFFFFFFF80400000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0xFFFFF450)) as i32 as i64 as u64;
                n.w64((n.r[26] as u32).wrapping_add(0x20), n.r[1]);
                n.r[27] = n.cop0_r32(12, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[27] = n.r[27] & n.r[1];
                n.cop0_w32(12, n.r[27] as u32, cyc);
                n.w64((n.r[26] as u32).wrapping_add(0x58), n.r[8]);
                n.w64((n.r[26] as u32).wrapping_add(0x60), n.r[9]);
                n.w64((n.r[26] as u32).wrapping_add(0x68), n.r[10]);
                n.w32((n.r[26] as u32).wrapping_add(0x18), 0u32);
                n.r[8] = n.cop0_r32(13, cyc);
                n.r[9] = n.r[8] & 0x7Cu64;
                n.r[10] = 0x0u64;
                let b_taken = n.r[9] != n.r[10];
                n.cycles = cyc; n.pc = if b_taken { 0x802DBAF0 } else { 0x802DBAB4 }; return;
            }
            0x802DBAB4 => {
                cyc += 4;
                n.r[9] = n.r[27] & n.r[8];
                n.r[10] = n.r[9] & 0x4000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBAD4; return;
                } else {
                    cur_pc = 0x802DBAC4;
                }
            }
            0x802DBAC4 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7754), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBB34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DBAD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbad4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBAD4 => {
                cyc += 3;
                n.r[10] = n.r[9] & 0x2000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBAF0;
                } else {
                    cur_pc = 0x802DBAE0;
                }
            }
            0x802DBAE0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7758), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802DBB34;
                } else {
                    cur_pc = 0x802DBAF0;
                }
            }
            0x802DBAF0 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7754), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r[26];
                n.w32((n.r[1] as u32).wrapping_add(0x7758), 0u32);
                n.r[26] = 0xFFFFFFFF80300000u64;
                n.r[26] = n.r32((n.r[26] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x20));
                n.w64((n.r[26] as u32).wrapping_add(0x20), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x118));
                n.w64((n.r[26] as u32).wrapping_add(0x118), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x58));
                n.w64((n.r[26] as u32).wrapping_add(0x58), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x60));
                n.w64((n.r[26] as u32).wrapping_add(0x60), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x68));
                n.w64((n.r[26] as u32).wrapping_add(0x68), n.r[9]);
                cur_pc = 0x802DBB34;
            }
            0x802DBB34 => {
                cyc += 16;
                n.r[8] = n.lo;
                n.w64((n.r[26] as u32).wrapping_add(0x108), n.r[8]);
                n.r[8] = n.hi;
                n.w64((n.r[26] as u32).wrapping_add(0x28), n.r[2]);
                n.w64((n.r[26] as u32).wrapping_add(0x30), n.r[3]);
                n.w64((n.r[26] as u32).wrapping_add(0x38), n.r[4]);
                n.w64((n.r[26] as u32).wrapping_add(0x40), n.r[5]);
                n.w64((n.r[26] as u32).wrapping_add(0x48), n.r[6]);
                n.w64((n.r[26] as u32).wrapping_add(0x50), n.r[7]);
                n.w64((n.r[26] as u32).wrapping_add(0x70), n.r[11]);
                n.w64((n.r[26] as u32).wrapping_add(0x78), n.r[12]);
                n.w64((n.r[26] as u32).wrapping_add(0x80), n.r[13]);
                n.w64((n.r[26] as u32).wrapping_add(0x88), n.r[14]);
                n.w64((n.r[26] as u32).wrapping_add(0x90), n.r[15]);
                n.w64((n.r[26] as u32).wrapping_add(0x98), n.r[16]);
                n.cycles = cyc; n.pc = 0x802DBB70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbb70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBB70 => {
                cyc += 18;
                n.w64((n.r[26] as u32).wrapping_add(0xA0), n.r[17]);
                n.w64((n.r[26] as u32).wrapping_add(0xA8), n.r[18]);
                n.w64((n.r[26] as u32).wrapping_add(0xB0), n.r[19]);
                n.w64((n.r[26] as u32).wrapping_add(0xB8), n.r[20]);
                n.w64((n.r[26] as u32).wrapping_add(0xC0), n.r[21]);
                n.w64((n.r[26] as u32).wrapping_add(0xC8), n.r[22]);
                n.w64((n.r[26] as u32).wrapping_add(0xD0), n.r[23]);
                n.w64((n.r[26] as u32).wrapping_add(0xD8), n.r[24]);
                n.w64((n.r[26] as u32).wrapping_add(0xE0), n.r[25]);
                n.w64((n.r[26] as u32).wrapping_add(0xE8), n.r[28]);
                n.w64((n.r[26] as u32).wrapping_add(0xF0), n.r[29]);
                n.w64((n.r[26] as u32).wrapping_add(0xF8), n.r[30]);
                n.w64((n.r[26] as u32).wrapping_add(0x100), n.r[31]);
                n.w64((n.r[26] as u32).wrapping_add(0x110), n.r[8]);
                n.r[8] = n.cop0_r32(14, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.r[8] = n.r32((n.r[26] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x802DBBB4;
            }
            0x802DBBB4 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBC08; return;
                } else {
                    cur_pc = 0x802DBBBC;
                }
            }
            0x802DBBBC => {
                cyc += 20;
                n.r[8] = n.fpu_cfc1(31);
                n.w32((n.r[26] as u32).wrapping_add(0x12C), n.r[8] as u32);
                n.fpu_sdc1(0, (n.r[26] as u32).wrapping_add(0x130));
                n.fpu_sdc1(2, (n.r[26] as u32).wrapping_add(0x138));
                n.fpu_sdc1(4, (n.r[26] as u32).wrapping_add(0x140));
                n.fpu_sdc1(6, (n.r[26] as u32).wrapping_add(0x148));
                n.fpu_sdc1(8, (n.r[26] as u32).wrapping_add(0x150));
                n.fpu_sdc1(10, (n.r[26] as u32).wrapping_add(0x158));
                n.fpu_sdc1(12, (n.r[26] as u32).wrapping_add(0x160));
                n.fpu_sdc1(14, (n.r[26] as u32).wrapping_add(0x168));
                n.fpu_sdc1(16, (n.r[26] as u32).wrapping_add(0x170));
                n.fpu_sdc1(18, (n.r[26] as u32).wrapping_add(0x178));
                n.fpu_sdc1(20, (n.r[26] as u32).wrapping_add(0x180));
                n.fpu_sdc1(22, (n.r[26] as u32).wrapping_add(0x188));
                n.fpu_sdc1(24, (n.r[26] as u32).wrapping_add(0x190));
                n.fpu_sdc1(26, (n.r[26] as u32).wrapping_add(0x198));
                n.fpu_sdc1(28, (n.r[26] as u32).wrapping_add(0x1A0));
                n.fpu_sdc1(30, (n.r[26] as u32).wrapping_add(0x1A8));
                n.cycles = cyc; n.pc = 0x802DBC08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbc08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBC08 => {
                cyc += 11;
                n.r[8] = n.cop0_r32(13, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x120), n.r[8] as u32);
                n.r[9] = 0xFFFFFFFFA4300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[26] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.r[9] = 0x2u64;
                n.w16((n.r[26] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7754)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBC54;
                } else {
                    cur_pc = 0x802DBC34;
                }
            }
            0x802DBC34 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), 0u32);
                n.r[4] = 0xFFFFFFFFC0000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DBC4Cu64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2B98; return;
            }
            0x802DBC4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC1A8; return;
                } else {
                    cur_pc = 0x802DBC54;
                }
            }
            0x802DBC54 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7758)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBCA0;
                } else {
                    cur_pc = 0x802DBC64;
                }
            }
            0x802DBC64 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), 0u32);
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7B40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBC88;
                } else {
                    cur_pc = 0x802DBC80;
                }
            }
            0x802DBC80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DBC88u64;
                n.r[4] = 0x78u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBC88 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7B44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B44), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC1A8; return;
                } else {
                    cur_pc = 0x802DBCA0;
                }
            }
            0x802DBCA0 => {
                cyc += 4;
                n.r[9] = n.r[8] & 0x7Cu64;
                n.r[10] = 0x24u64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF24; return;
                } else {
                    cur_pc = 0x802DBCB0;
                }
            }
            0x802DBCB0 => {
                cyc += 3;
                n.r[10] = 0x2Cu64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC06C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DBCBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbcbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBCBC => {
                cyc += 3;
                n.r[10] = 0x0u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF88; return;
                } else {
                    cur_pc = 0x802DBCC8;
                }
            }
            0x802DBCC8 => {
                cyc += 2;
                n.r[16] = n.r[27] & n.r[8];
                cur_pc = 0x802DBCCC;
            }
            0x802DBCCC => {
                cyc += 4;
                n.r[9] = n.r[16] & 0xFF00u64;
                n.r[10] = ((n.r[9] as u32) >> 12) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802DBCE4;
                } else {
                    cur_pc = 0x802DBCDC;
                }
            }
            0x802DBCDC => {
                cyc += 3;
                n.r[10] = ((n.r[9] as u32) >> 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802DBCE4;
            }
            0x802DBCE4 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[1] as u32).wrapping_sub(0x2240)) as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_sub(0x2220)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DBD04 => {
                cyc += 4;
                n.r[9] = n.cop0_r32(11, cyc);
                n.cop0_w32(11, n.r[9] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802DBD14u64;
                n.r[4] = 0x18u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBD14 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.r[1] = n.r[1] | 0x7FFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DBCCC; return; }
                    cur_pc = 0x802DBCCC;
                } else {
                    cur_pc = 0x802DBD24;
                }
            }
            0x802DBD24 => {
                cyc += 6;
                n.r[10] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_add(0x7740)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBD44;
                } else {
                    cur_pc = 0x802DBD3C;
                }
            }
            0x802DBD3C => {
                cyc += 2;
                let j_tgt = n.r[10] as u32;
                n.r[31] = 0xFFFFFFFF802DBD44u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DBD44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DBD4Cu64;
                n.r[4] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbd4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBD4C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFF7FFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBCCC; return;
                } else {
                    cur_pc = 0x802DBD58;
                }
            }
            0x802DBD58 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFFA4300000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[17] = n.r[17] & 0x3Fu64;
                n.r[9] = n.r[17] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBDB8;
                } else {
                    cur_pc = 0x802DBD70;
                }
            }
            0x802DBD70 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFFA4040000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = 0x8u64;
                n.r[1] = 0xFFFFFFFFA4040000u64;
                n.r[12] = n.r[12] & 0x300u64;
                n.r[17] = n.r[17] & 0x3Eu64;
                let b_taken = n.r[12] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802DBDA8;
                } else {
                    cur_pc = 0x802DBD90;
                }
            }
            0x802DBD90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DBD98u64;
                n.r[4] = 0x20u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBD98 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    cur_pc = 0x802DBDA0;
                }
            }
            0x802DBDA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802DBDB8;
                } else {
                    cur_pc = 0x802DBDA8;
                }
            }
            0x802DBDA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DBDB0u64;
                n.r[4] = 0x58u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBDB0 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    cur_pc = 0x802DBDB8;
                }
            }
            0x802DBDB8 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x8u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFFA4400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBDDC; return;
                } else {
                    cur_pc = 0x802DBDC4;
                }
            }
            0x802DBDC4 => {
                cyc += 4;
                n.r[17] = n.r[17] & 0x37u64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF802DBDD4u64;
                n.r[4] = 0x38u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbdd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBDD4 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    cur_pc = 0x802DBDDC;
                }
            }
            0x802DBDDC => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x4u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBE08;
                } else {
                    cur_pc = 0x802DBDE8;
                }
            }
            0x802DBDE8 => {
                cyc += 6;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFFA4500000u64;
                n.r[17] = n.r[17] & 0x3Bu64;
                n.w32((n.r[1] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802DBE00u64;
                n.r[4] = 0x30u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBE00 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    cur_pc = 0x802DBE08;
                }
            }
            0x802DBE08 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x2u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFFA4800000u64;
                if b_taken {
                    cur_pc = 0x802DBE2C;
                } else {
                    cur_pc = 0x802DBE14;
                }
            }
            0x802DBE14 => {
                cyc += 4;
                n.r[17] = n.r[17] & 0x3Du64;
                n.w32((n.r[1] as u32).wrapping_add(0x18), 0u32);
                n.r[31] = 0xFFFFFFFF802DBE24u64;
                n.r[4] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBE24 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    cur_pc = 0x802DBE2C;
                }
            }
            0x802DBE2C => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x10u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE58; return;
                } else {
                    cur_pc = 0x802DBE38;
                }
            }
            0x802DBE38 => {
                cyc += 6;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFFA4600000u64;
                n.r[17] = n.r[17] & 0x2Fu64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802DBE50u64;
                n.r[4] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBE50 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBE7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DBE58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbe58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBE58 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x20u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBE7C;
                } else {
                    cur_pc = 0x802DBE64;
                }
            }
            0x802DBE64 => {
                cyc += 6;
                n.r[9] = 0x800u64;
                n.r[1] = 0xFFFFFFFFA4300000u64;
                n.r[17] = n.r[17] & 0x1Fu64;
                n.w32(n.r[1] as u32, n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802DBE7Cu64;
                n.r[4] = 0x48u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBE7C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFBFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBCCC; return;
                } else {
                    cur_pc = 0x802DBE88;
                }
            }
            0x802DBE88 => {
                cyc += 9;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[27] = n.r[27] & n.r[1];
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x6598)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                if b_taken {
                    cur_pc = 0x802DBEB4;
                } else {
                    cur_pc = 0x802DBEAC;
                }
            }
            0x802DBEAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF3C; return;
                } else {
                    cur_pc = 0x802DBEB4;
                }
            }
            0x802DBEB4 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802DBEC4u64;
                n.r[4] = 0x70u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBEC4 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                n.r[16] = n.r[16] & n.r[1];
                n.r[27] = n.r32((n.r[10] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[27] = n.r[27] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x118), n.r[27] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF3C; return;
                } else {
                    cur_pc = 0x802DBEE4;
                }
            }
            0x802DBEE4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFFFFFFFDFFu64;
                n.r[8] = n.r[8] & n.r[1];
                n.cop0_w32(13, n.r[8] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802DBEF8u64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBEF8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFDFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBCCC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DBF04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbf04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBF04 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFFFFFFFEFFu64;
                n.r[8] = n.r[8] & n.r[1];
                n.cop0_w32(13, n.r[8] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802DBF18u64;
                n.r[4] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBF18 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFEFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBCCC; return;
                } else {
                    cur_pc = 0x802DBF24;
                }
            }
            0x802DBF24 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.w16((n.r[26] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802DBF34u64;
                n.r[4] = 0x50u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBF34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802DBF3C;
                } else {
                    cur_pc = 0x802DBF3C;
                }
            }
            0x802DBF3C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[26] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DBF70;
                } else {
                    cur_pc = 0x802DBF58;
                }
            }
            0x802DBF58 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r[26];
                n.r[31] = 0xFFFFFFFF802DBF68u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802DBF68 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            0x802DBF70 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32(n.r[26] as u32, n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[26] as u32);
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            0x802DBF88 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7774), n.r[26] as u32);
                n.r[9] = 0x1u64;
                n.w16((n.r[26] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[26] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[10] = n.cop0_r32(8, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x124), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802DBFB0u64;
                n.r[4] = 0x60u64;
                n.cycles = cyc; n.pc = 0x802DBFB8; return;
            }
            0x802DBFB0 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dbfb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DBFB8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF180)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[18] = n.r[31];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC064; return;
                } else {
                    cur_pc = 0x802DBFD4;
                }
            }
            0x802DBFD4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC064; return;
                } else {
                    cur_pc = 0x802DBFE8;
                }
            }
            0x802DBFE8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[12] as i32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC000; return;
                } else {
                    cur_pc = 0x802DBFFC;
                }
            }
            0x802DBFFC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802DBFFC); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

