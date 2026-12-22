// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802CD018 {
            if v_pc < 0x802CC7B0 {
                if v_pc < 0x802CC3AC {
                    if v_pc < 0x802CC1EC {
                        if v_pc >= 0x802CC014 && v_pc <= 0x802CC0A0 { f_802cc014(n); }
                        else                         if v_pc >= 0x802CC0C8 && v_pc <= 0x802CC15C { f_802cc0c8(n); }
                        else                         if v_pc >= 0x802CC16C && v_pc <= 0x802CC1E0 { f_802cc16c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CC1EC && v_pc <= 0x802CC254 { f_802cc1ec(n); }
                        else                         if v_pc >= 0x802CC27C && v_pc <= 0x802CC2E8 { f_802cc27c(n); }
                        else                         if v_pc >= 0x802CC2FC && v_pc <= 0x802CC328 { f_802cc2fc(n); }
                        else                         if v_pc >= 0x802CC330 && v_pc <= 0x802CC330 { f_802cc330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CC56C {
                        if v_pc >= 0x802CC3AC && v_pc <= 0x802CC440 { f_802cc3ac(n); }
                        else                         if v_pc >= 0x802CC444 && v_pc <= 0x802CC4D8 { f_802cc444(n); }
                        else                         if v_pc >= 0x802CC4E8 && v_pc <= 0x802CC558 { f_802cc4e8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CC56C && v_pc <= 0x802CC5FC { f_802cc56c(n); }
                        else                         if v_pc >= 0x802CC60C && v_pc <= 0x802CC684 { f_802cc60c(n); }
                        else                         if v_pc >= 0x802CC688 && v_pc <= 0x802CC704 { f_802cc688(n); }
                        else                         if v_pc >= 0x802CC70C && v_pc <= 0x802CC79C { f_802cc70c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CCB4C {
                    if v_pc < 0x802CC920 {
                        if v_pc >= 0x802CC7B0 && v_pc <= 0x802CC844 { f_802cc7b0(n); }
                        else                         if v_pc >= 0x802CC848 && v_pc <= 0x802CC88C { f_802cc848(n); }
                        else                         if v_pc >= 0x802CC8B8 && v_pc <= 0x802CC8B8 { f_802cc8b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CC920 && v_pc <= 0x802CC9A0 { f_802cc920(n); }
                        else                         if v_pc >= 0x802CC9AC && v_pc <= 0x802CC9AC { f_802cc9ac(n); }
                        else                         if v_pc >= 0x802CCA2C && v_pc <= 0x802CCAC0 { f_802cca2c(n); }
                        else                         if v_pc >= 0x802CCAD4 && v_pc <= 0x802CCB38 { f_802ccad4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CCDB0 {
                        if v_pc >= 0x802CCB4C && v_pc <= 0x802CCB4C { f_802ccb4c(n); }
                        else                         if v_pc >= 0x802CCBCC && v_pc <= 0x802CCC30 { f_802ccbcc(n); }
                        else                         if v_pc >= 0x802CCC68 && v_pc <= 0x802CCCFC { f_802ccc68(n); }
                        else                         if v_pc >= 0x802CCD0C && v_pc <= 0x802CCD80 { f_802ccd0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CCDB0 && v_pc <= 0x802CCE14 { f_802ccdb0(n); }
                        else                         if v_pc >= 0x802CCE40 && v_pc <= 0x802CCEC4 { f_802cce40(n); }
                        else                         if v_pc >= 0x802CCED4 && v_pc <= 0x802CCF60 { f_802cced4(n); }
                        else                         if v_pc >= 0x802CCF68 && v_pc <= 0x802CCFB8 { f_802ccf68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802CD800 {
                if v_pc < 0x802CD428 {
                    if v_pc < 0x802CD1E0 {
                        if v_pc >= 0x802CD018 && v_pc <= 0x802CD098 { f_802cd018(n); }
                        else                         if v_pc >= 0x802CD0BC && v_pc <= 0x802CD148 { f_802cd0bc(n); }
                        else                         if v_pc >= 0x802CD158 && v_pc <= 0x802CD1C8 { f_802cd158(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CD1E0 && v_pc <= 0x802CD270 { f_802cd1e0(n); }
                        else                         if v_pc >= 0x802CD278 && v_pc <= 0x802CD31C { f_802cd278(n); }
                        else                         if v_pc >= 0x802CD324 && v_pc <= 0x802CD37C { f_802cd324(n); }
                        else                         if v_pc >= 0x802CD380 && v_pc <= 0x802CD41C { f_802cd380(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CD5CC {
                        if v_pc >= 0x802CD428 && v_pc <= 0x802CD4A0 { f_802cd428(n); }
                        else                         if v_pc >= 0x802CD4A8 && v_pc <= 0x802CD4A8 { f_802cd4a8(n); }
                        else                         if v_pc >= 0x802CD524 && v_pc <= 0x802CD5B8 { f_802cd524(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CD5CC && v_pc <= 0x802CD64C { f_802cd5cc(n); }
                        else                         if v_pc >= 0x802CD660 && v_pc <= 0x802CD6F0 { f_802cd660(n); }
                        else                         if v_pc >= 0x802CD700 && v_pc <= 0x802CD778 { f_802cd700(n); }
                        else                         if v_pc >= 0x802CD77C && v_pc <= 0x802CD7F8 { f_802cd77c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CDBE0 {
                    if v_pc < 0x802CD9AC {
                        if v_pc >= 0x802CD800 && v_pc <= 0x802CD890 { f_802cd800(n); }
                        else                         if v_pc >= 0x802CD8A4 && v_pc <= 0x802CD938 { f_802cd8a4(n); }
                        else                         if v_pc >= 0x802CD93C && v_pc <= 0x802CD980 { f_802cd93c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CD9AC && v_pc <= 0x802CD9AC { f_802cd9ac(n); }
                        else                         if v_pc >= 0x802CDA10 && v_pc <= 0x802CDA90 { f_802cda10(n); }
                        else                         if v_pc >= 0x802CDAB8 && v_pc <= 0x802CDAE8 { f_802cdab8(n); }
                        else                         if v_pc >= 0x802CDB40 && v_pc <= 0x802CDBD8 { f_802cdb40(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CDDF4 {
                        if v_pc >= 0x802CDBE0 && v_pc <= 0x802CDC4C { f_802cdbe0(n); }
                        else                         if v_pc >= 0x802CDC7C && v_pc <= 0x802CDD00 { f_802cdc7c(n); }
                        else                         if v_pc >= 0x802CDD08 && v_pc <= 0x802CDD4C { f_802cdd08(n); }
                        else                         if v_pc >= 0x802CDD74 && v_pc <= 0x802CDD74 { f_802cdd74(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CDDF4 && v_pc <= 0x802CDE90 { f_802cddf4(n); }
                        else                         if v_pc >= 0x802CDE98 && v_pc <= 0x802CDEF8 { f_802cde98(n); }
                        else                         if v_pc >= 0x802CDF00 && v_pc <= 0x802CDF10 { f_802cdf00(n); }
                        else                         if v_pc >= 0x802CDF94 && v_pc <= 0x802CDFFC { f_802cdf94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802CC014 || nxt > 0x802CDFFC { return; }
    }
}

pub fn f_802cc014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC014 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC020u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802CC020 => {
                cyc += 5;
                n.r[1] = 0x442F0000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CC034u64;
                n.r[15] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802CC034 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x70BD)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802CC050;
                } else {
                    cur_pc = 0x802CC044;
                }
            }
            0x802CC044 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CC050u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802CC050 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC068u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802CC068 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[25] = 0x2BCu64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC0A0u64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802CC0A0 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC0E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC0C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc0c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC0C8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802CC0DCu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CC0DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CC0F8;
                } else {
                    cur_pc = 0x802CC0E4;
                }
            }
            0x802CC0E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802CC0F8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CC0F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC100u64;
                n.cycles = cyc; n.pc = 0x802CC70C; return;
            }
            0x802CC100 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6430)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x96u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CC14Cu64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802CC14C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC154u64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802CC154 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC15Cu64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802CC15C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC1A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC16C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc16c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC16C => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CC18Cu64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CC18C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC204; return;
                } else {
                    cur_pc = 0x802CC19C;
                }
            }
            0x802CC19C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC328; return;
                } else {
                    cur_pc = 0x802CC1A4;
                }
            }
            0x802CC1A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC1ACu64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802CC1AC => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CC1BCu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BD), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802CC1BC => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CC1D0;
                } else {
                    cur_pc = 0x802CC1CC;
                }
            }
            0x802CC1CC => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802CC1D0;
            }
            0x802CC1D0 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CC1E0;
                } else {
                    cur_pc = 0x802CC1DC;
                }
            }
            0x802CC1DC => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CC1E0;
            }
            0x802CC1E0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC1F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC1EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc1ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC1EC => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CC1F4;
            }
            0x802CC1F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC2CC; return;
                } else {
                    cur_pc = 0x802CC1FC;
                }
            }
            0x802CC1FC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC2CC; return;
                } else {
                    cur_pc = 0x802CC208;
                }
            }
            0x802CC204 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CC208;
            }
            0x802CC208 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BD), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802CC23C;
                } else {
                    cur_pc = 0x802CC220;
                }
            }
            0x802CC220 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC254;
                } else {
                    cur_pc = 0x802CC23C;
                }
            }
            0x802CC23C => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802CC254;
            }
            0x802CC254 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC27Cu64;
                n.r[8] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc27c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC27C => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BC), n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CC2A4;
                } else {
                    cur_pc = 0x802CC294;
                }
            }
            0x802CC294 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802CC2B4;
                } else {
                    cur_pc = 0x802CC29C;
                }
            }
            0x802CC29C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x32u64;
                if b_taken {
                    cur_pc = 0x802CC2B4;
                } else {
                    cur_pc = 0x802CC2A4;
                }
            }
            0x802CC2A4 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-49i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CC2B4;
                } else {
                    cur_pc = 0x802CC2B0;
                }
            }
            0x802CC2B0 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFCEu64;
                cur_pc = 0x802CC2B4;
            }
            0x802CC2B4 => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC2C4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802CC70C; return;
            }
            0x802CC2C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC330; return;
                } else {
                    cur_pc = 0x802CC2CC;
                }
            }
            0x802CC2CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC2D4u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802CC2D4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802CC2E8u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2650));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802CC2E8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x70C0), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802CC2FCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc2fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC2FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC304u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802CC304 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CC320u64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CC320 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC330; return;
                } else {
                    cur_pc = 0x802CC328;
                }
            }
            0x802CC328 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BD), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802CC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc330(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC330 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[4] as u32);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443C)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443E)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802CC3ACu64;
                n.r[5] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc3ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC3AC => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802CC400 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1A)) as u64;
                cur_pc = 0x802CC408;
            }
            0x802CC408 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC428;
                } else {
                    cur_pc = 0x802CC418;
                }
            }
            0x802CC418 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC454; return;
                } else {
                    cur_pc = 0x802CC428;
                }
            }
            0x802CC428 => {
                cyc += 6;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = n.r8((n.r[20] as u32).wrapping_sub(0x70BB)) as u64;
                n.r[1] = 0xEu64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[20] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC444; return;
                } else {
                    cur_pc = 0x802CC440;
                }
            }
            0x802CC440 => {
                cyc += 2;
                n.r[20] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802CC444; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC444 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BB), n.r[20] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[20] as u32) >> 1) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC460;
                } else {
                    cur_pc = 0x802CC454;
                }
            }
            0x802CC454 => {
                cyc += 4;
                n.r[20] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BB), n.r[20] as u8);
                cur_pc = 0x802CC460;
            }
            0x802CC460 => {
                cyc += 6;
                n.fpu_mtc1(2, 0u32);
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[3] = n.r[20];
                n.r[31] = 0xFFFFFFFF802CC478u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802CC478 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[3] = n.r[20];
                n.r[31] = 0xFFFFFFFF802CC48Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802CC48C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC494u64;
                n.cycles = cyc; n.pc = 0x802CC56C; return;
            }
            0x802CC494 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8F42)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802CC4B4;
                } else {
                    cur_pc = 0x802CC4A8;
                }
            }
            0x802CC4A8 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC540; return;
                } else {
                    cur_pc = 0x802CC4B4;
                }
            }
            0x802CC4B4 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC540; return;
                } else {
                    cur_pc = 0x802CC4C4;
                }
            }
            0x802CC4C4 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8F42)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CC4D8u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            0x802CC4D8 => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (15i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC4E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc4e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC4E8 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xDu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CC514u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802CC514 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xDu64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CC540u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802CC540 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CC550;
                } else {
                    cur_pc = 0x802CC54C;
                }
            }
            0x802CC54C => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CC550;
            }
            0x802CC550 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CC558u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802CC558 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc56c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC56C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802CC5EC;
            }
            0x802CC5EC => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC688; return;
                } else {
                    cur_pc = 0x802CC5FC;
                }
            }
            0x802CC5FC => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC688; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC60C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc60c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC60C => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC688; return;
                } else {
                    cur_pc = 0x802CC61C;
                }
            }
            0x802CC61C => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC688; return;
                } else {
                    cur_pc = 0x802CC628;
                }
            }
            0x802CC628 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                cur_pc = 0x802CC630;
            }
            0x802CC630 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x70D8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFE70u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x70D0)) as i32 as i64 as u64;
                n.r[6] = 0xFAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[8] = 0x32u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802CC684u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802CC684 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CC688; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc688(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC688 => {
                cyc += 32;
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
                cur_pc = 0x802CC704;
            }
            0x802CC704 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc70c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC70C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC750;
                } else {
                    cur_pc = 0x802CC73C;
                }
            }
            0x802CC73C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC760;
                } else {
                    cur_pc = 0x802CC750;
                }
            }
            0x802CC750 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CC760;
            }
            0x802CC760 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802CC79Cu64;
                n.r[23] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802CC79C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CC7C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CC7B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc7b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC7B0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CC7CC;
                } else {
                    cur_pc = 0x802CC7C0;
                }
            }
            0x802CC7C0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802CC7CC;
            }
            0x802CC7CC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xDu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC814u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802CC814 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC834u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802CC834 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CC844 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802CC848; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc848(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC848 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802CC880;
                } else {
                    cur_pc = 0x802CC858;
                }
            }
            0x802CC858 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CC880;
                } else {
                    cur_pc = 0x802CC868;
                }
            }
            0x802CC868 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802CC880;
                } else {
                    cur_pc = 0x802CC878;
                }
            }
            0x802CC878 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x264C));
                if b_taken {
                    cur_pc = 0x802CC88C;
                } else {
                    cur_pc = 0x802CC880;
                }
            }
            0x802CC880 => {
                cyc += 4;
                n.r[1] = 0x41300000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802CC88C;
            }
            0x802CC88C => {
                cyc += 11;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[14] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc8b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC8B8 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x96u64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x6u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc920(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC920 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xEu64;
                n.r[31] = 0xFFFFFFFF802CC9A0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802CC9A0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CC9ACu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cc9ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CC9AC => {
                cyc += 33;
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF06u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE70u64;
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CCA2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cca2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCA2C => {
                cyc += 12;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCA5Cu64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802CCA5C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CCA98u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802CCA98 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCAACu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CCAAC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCAC0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CCAC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCAD4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccad4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCAD4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCAECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CCAEC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCB00u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CCB00 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CCB14u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CCB14 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCB24u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802CCB24 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CCB38u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CCB38 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802CCB4Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccb4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCB4C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x14Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9312)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CCBCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccbcc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCBCC => {
                cyc += 15;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CED), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CEC), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xEu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCC08u64;
                n.r[11] = 0x55F0u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802CCC08 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xEu64;
                n.r[5] = 0x3Cu64;
                n.r[6] = 0x19u64;
                n.r[31] = 0xFFFFFFFF802CCC20u64;
                n.r[7] = 0x19u64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802CCC20 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCC30u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802CD068; return;
            }
            0x802CCC30 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCC68u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccc68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCC68 => {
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
            0x802CCC8C => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CCC90;
            }
            0x802CCC90 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802CCCC8u64;
                n.r[5] = 0x7Bu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802CCCC8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CCCD8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CCD20; return;
                } else {
                    cur_pc = 0x802CCCFC;
                }
            }
            0x802CCCFC => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CCD20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CCD0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccd0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCD0C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CCD20;
                } else {
                    cur_pc = 0x802CCD1C;
                }
            }
            0x802CCD1C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802CCD20;
            }
            0x802CCD20 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CCD34 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x6CF8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x6CF4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCD64u64;
                n.r[6] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802CCD64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CCD6Cu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802CCD6C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CCD80 => {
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
                n.cycles = cyc; n.pc = 0x802CCDB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccdb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCDB0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802CCE00;
            }
            0x802CCE00 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCE0Cu64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802CCE0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CCE14u64;
                n.cycles = cyc; n.pc = 0x802CD800; return;
            }
            0x802CCE14 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCE40u64;
                n.r[5] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cce40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCE40 => {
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
            0x802CCE90 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[7] = 0xEu64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCEC4u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802CCEC4 => {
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

pub fn f_802cced4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCED4 => {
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCF10u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CCF10 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCF30u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802CCF30 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCF3Cu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CCF3C => {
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
            0x802CCF60 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CCF68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ccf68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CCF68 => {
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
                n.r[31] = 0xFFFFFFFF802CCF9Cu64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802CCF9C => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CCFB0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802CCFB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CCFB8u64;
                n.cycles = cyc; n.pc = 0x802CD9AC; return;
            }
            0x802CCFB8 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[25] = 0x320u64;
                n.r[30] = 0x1F4u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD018u64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd018(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD018 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD020u64;
                n.cycles = cyc; n.pc = 0x802CD800; return;
            }
            0x802CD020 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD04Cu64;
                n.r[5] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CD04C => {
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
            0x802CD068 => {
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
                cur_pc = 0x802CD098;
            }
            0x802CD098 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802CD0BCu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CCE90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd0bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD0BC => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD0E8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802CD0E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD0F0u64;
                n.r[5] = 0x54u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802CD0F0 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802CD104;
                } else {
                    cur_pc = 0x802CD0FC;
                }
            }
            0x802CD0FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD104u64;
                n.cycles = cyc; n.pc = 0x802CD578; return;
            }
            0x802CD104 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802CD11C;
                } else {
                    cur_pc = 0x802CD114;
                }
            }
            0x802CD114 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD11Cu64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802CD11C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD124u64;
                n.cycles = cyc; n.pc = 0x802CD9AC; return;
            }
            0x802CD124 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD12Cu64;
                n.cycles = cyc; n.pc = 0x802CD938; return;
            }
            0x802CD12C => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x19u64;
                n.r[31] = 0xFFFFFFFF802CD148u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802CD148 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x6CEC)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD168; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CD158; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd158(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD158 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD160u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802CD160 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CD174;
                } else {
                    cur_pc = 0x802CD168;
                }
            }
            0x802CD168 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CEC), n.r[9] as u8);
                cur_pc = 0x802CD174;
            }
            0x802CD174 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x4E20u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD18Cu64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802CD18C => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD198u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802CD198 => {
                cyc += 5;
                n.r[1] = 0x44480000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CD1ACu64;
                n.r[15] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802CD1AC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x6CED)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802CD1C8;
                } else {
                    cur_pc = 0x802CD1BC;
                }
            }
            0x802CD1BC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CD1C8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF9310)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802CD1C8 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD1E0u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd1e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD1E0 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[25] = 0x320u64;
                n.r[30] = 0x1F4u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD218u64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802CD218 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CD25C;
                } else {
                    cur_pc = 0x802CD240;
                }
            }
            0x802CD240 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802CD254u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CD254 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CD270;
                } else {
                    cur_pc = 0x802CD25C;
                }
            }
            0x802CD25C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802CD270u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CD270 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD278u64;
                n.cycles = cyc; n.pc = 0x802CD800; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD278 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6440)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x96u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CD2C4u64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802CD2C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD2CCu64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802CD2CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD2D4u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802CD2D4 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802CD31C;
                } else {
                    cur_pc = 0x802CD2E4;
                }
            }
            0x802CD2E4 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CD304u64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CD304 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD37C; return;
                } else {
                    cur_pc = 0x802CD314;
                }
            }
            0x802CD314 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD4A0; return;
                } else {
                    cur_pc = 0x802CD31C;
                }
            }
            0x802CD31C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD324u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd324(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD324 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CD334u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CED), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802CD334 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CD348;
                } else {
                    cur_pc = 0x802CD344;
                }
            }
            0x802CD344 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802CD348;
            }
            0x802CD348 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CD358;
                } else {
                    cur_pc = 0x802CD354;
                }
            }
            0x802CD354 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CD358;
            }
            0x802CD358 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CD36C;
                } else {
                    cur_pc = 0x802CD364;
                }
            }
            0x802CD364 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CD36C;
            }
            0x802CD36C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD444; return;
                } else {
                    cur_pc = 0x802CD374;
                }
            }
            0x802CD374 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CD380; return;
                }
            }
            0x802CD37C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.cycles = cyc; n.pc = 0x802CD380; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd380(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD380 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CED), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802CD3B4;
                } else {
                    cur_pc = 0x802CD398;
                }
            }
            0x802CD398 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CD3CC;
                } else {
                    cur_pc = 0x802CD3B4;
                }
            }
            0x802CD3B4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802CD3CC;
            }
            0x802CD3CC => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD3F4u64;
                n.r[8] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802CD3F4 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CEC), n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CD41C;
                } else {
                    cur_pc = 0x802CD40C;
                }
            }
            0x802CD40C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD42C; return;
                } else {
                    cur_pc = 0x802CD414;
                }
            }
            0x802CD414 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD42C; return;
                } else {
                    cur_pc = 0x802CD41C;
                }
            }
            0x802CD41C => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-49i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD42C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CD428; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD428 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFCEu64;
                cur_pc = 0x802CD42C;
            }
            0x802CD42C => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD43Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802CD800; return;
            }
            0x802CD43C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD4A8; return;
                } else {
                    cur_pc = 0x802CD444;
                }
            }
            0x802CD444 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD44Cu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802CD44C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802CD460u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2640));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802CD460 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x6CF0), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802CD474u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802CD474 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD47Cu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802CD47C => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CD498u64;
                n.r[24] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CD498 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD4A8; return;
                } else {
                    cur_pc = 0x802CD4A0;
                }
            }
            0x802CD4A0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CED), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802CD4A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd4a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD4A8 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[4] as u32);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443C)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443E)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802CD524u64;
                n.r[5] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd524(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD524 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802CD578 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802CD588u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CD660; return;
            }
            0x802CD588 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF9312)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802CD5A8;
                } else {
                    cur_pc = 0x802CD59C;
                }
            }
            0x802CD59C => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD634; return;
                } else {
                    cur_pc = 0x802CD5A8;
                }
            }
            0x802CD5A8 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD634; return;
                } else {
                    cur_pc = 0x802CD5B8;
                }
            }
            0x802CD5B8 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF9312)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CD5CCu64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd5cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD5CC => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (15i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802CD634;
                } else {
                    cur_pc = 0x802CD5DC;
                }
            }
            0x802CD5DC => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xEu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CD608u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802CD608 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xEu64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CD634u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802CD634 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CD644;
                } else {
                    cur_pc = 0x802CD640;
                }
            }
            0x802CD640 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CD644;
            }
            0x802CD644 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CD64Cu64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802CD64C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd660(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD660 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802CD6E0;
            }
            0x802CD6E0 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD77C; return;
                } else {
                    cur_pc = 0x802CD6F0;
                }
            }
            0x802CD6F0 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD77C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CD700; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd700(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD700 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD77C; return;
                } else {
                    cur_pc = 0x802CD710;
                }
            }
            0x802CD710 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD77C; return;
                } else {
                    cur_pc = 0x802CD71C;
                }
            }
            0x802CD71C => {
                cyc += 3;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                cur_pc = 0x802CD724;
            }
            0x802CD724 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x6D08)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFE70u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x6D00)) as i32 as i64 as u64;
                n.r[6] = 0xFAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[8] = 0x32u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802CD778u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802CD778 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CD77C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD77C => {
                cyc += 32;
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
                cur_pc = 0x802CD7F8;
            }
            0x802CD7F8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd800(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD800 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CD844;
                } else {
                    cur_pc = 0x802CD830;
                }
            }
            0x802CD830 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CD854;
                } else {
                    cur_pc = 0x802CD844;
                }
            }
            0x802CD844 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CD854;
            }
            0x802CD854 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802CD890u64;
                n.r[23] = 0x55F0u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802CD890 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CD8B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CD8A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd8a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD8A4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF9308)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CD8C0;
                } else {
                    cur_pc = 0x802CD8B4;
                }
            }
            0x802CD8B4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF930C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802CD8C0;
            }
            0x802CD8C0 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF92F8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9300)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xEu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD908u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802CD908 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF9304)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CD928u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802CD928 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CD938 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802CD93C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd93c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD93C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802CD974;
                } else {
                    cur_pc = 0x802CD94C;
                }
            }
            0x802CD94C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CD974;
                } else {
                    cur_pc = 0x802CD95C;
                }
            }
            0x802CD95C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802CD974;
                } else {
                    cur_pc = 0x802CD96C;
                }
            }
            0x802CD96C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x263C));
                if b_taken {
                    cur_pc = 0x802CD980;
                } else {
                    cur_pc = 0x802CD974;
                }
            }
            0x802CD974 => {
                cyc += 4;
                n.r[1] = 0x41300000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802CD980;
            }
            0x802CD980 => {
                cyc += 11;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[14] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cd9ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CD9AC => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x3Cu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cda10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDA10 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x50000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x382C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x91C8u64;
                n.r[11] = ((n.r[4] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[16] = 0x0u64;
                n.r[17] = 0x0u64;
                n.r[18] = 0x0u64;
                n.r[19] = 0x0u64;
                n.r[20] = 0x0u64;
                n.r[21] = 0x0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[21] = n.r[21];
                n.r[20] = n.r[20];
                n.r[19] = n.r[19];
                n.r[18] = n.r[18];
                n.r[17] = n.r[17];
                n.r[16] = n.r[16];
                cur_pc = 0x802CDA90;
            }
            0x802CDA90 => {
                cyc += 10;
                n.r[15] = n.r[15];
                n.r[14] = n.r[14];
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[9] = n.r[9];
                n.r[8] = n.r[8];
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CDAB8u64;
                n.r[10] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdab8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDAB8 => {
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
            0x802CDAE8 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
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
                n.r[14] = n.r[4];
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CDB40u64;
                n.r[13] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C18D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdb40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDB40 => {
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
            0x802CDB70 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x6CD6), n.r[5] as u16);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[5] = n.r[4];
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[30] = 0x0u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                cur_pc = 0x802CDBD8;
            }
            0x802CDBD8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDC2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CDBE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdbe0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDBE0 => {
                cyc += 5;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CDBF4u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x802CDBF4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802CDC24;
                } else {
                    cur_pc = 0x802CDBFC;
                }
            }
            0x802CDBFC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802CDC1C;
                } else {
                    cur_pc = 0x802CDC0C;
                }
            }
            0x802CDC0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDC14u64;
                n.cycles = cyc; n.pc = 0x802BD8C8; return;
            }
            0x802CDC14 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802CDC24;
                } else {
                    cur_pc = 0x802CDC1C;
                }
            }
            0x802CDC1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDC24u64;
                n.cycles = cyc; n.pc = 0x802CDC7C; return;
            }
            0x802CDC24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDBD8; return;
                } else {
                    cur_pc = 0x802CDC2C;
                }
            }
            0x802CDC2C => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x742F)) as u64;
                n.r[2] = n.r[30];
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802CDC4C;
                } else {
                    cur_pc = 0x802CDC40;
                }
            }
            0x802CDC40 => {
                cyc += 4;
                n.w16((n.r[1] as u32).wrapping_add(0x7410), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7412), 0u64 as u16);
                cur_pc = 0x802CDC4C;
            }
            0x802CDC4C => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdc7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDC7C => {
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
                cur_pc = 0x802CDCBC;
            }
            0x802CDCBC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDD4C; return;
                } else {
                    cur_pc = 0x802CDCC4;
                }
            }
            0x802CDCC4 => {
                cyc += 3;
                n.r[6] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CDCBC; return; }
                    cur_pc = 0x802CDCBC;
                } else {
                    cur_pc = 0x802CDCD0;
                }
            }
            0x802CDCD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDCD8u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x802CDCD8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDD44; return;
                } else {
                    cur_pc = 0x802CDCE0;
                }
            }
            0x802CDCE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDCE8u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x802CDCE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDCF0u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x802CDCF0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDD18; return;
                } else {
                    cur_pc = 0x802CDCF8;
                }
            }
            0x802CDCF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDD00u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x802CDD00 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDD18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CDD08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdd08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDD08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDD10u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x802CDD10 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802CDD44;
                } else {
                    cur_pc = 0x802CDD18;
                }
            }
            0x802CDD18 => {
                cyc += 2;
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    cur_pc = 0x802CDD38;
                } else {
                    cur_pc = 0x802CDD20;
                }
            }
            0x802CDD20 => {
                cyc += 4;
                n.r[30] = 0xFFFFFFFF80400000u64;
                n.r[30] = n.r16((n.r[30] as u32).wrapping_sub(0x6CD6)) as u64;
                let b_taken = n.r[30] == 0u64;
                if b_taken {
                    cur_pc = 0x802CDD38;
                } else {
                    cur_pc = 0x802CDD30;
                }
            }
            0x802CDD30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDD38u64;
                n.cycles = cyc; n.pc = 0x802CDD74; return;
            }
            0x802CDD38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDD40u64;
                n.cycles = cyc; n.pc = 0x802BF264; return;
            }
            0x802CDD40 => {
                cyc += 2;
                n.r[30] = 0x1u64;
                cur_pc = 0x802CDD44;
            }
            0x802CDD44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDCBC; return;
                } else {
                    cur_pc = 0x802CDD4C;
                }
            }
            0x802CDD4C => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdd74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDD74 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE4)) as i32 as i64 as u64;
                n.r[15] = 0xAu64;
                n.w8(n.r[28] as u32, n.r[15] as u8);
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xC8u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE8)) as i32 as i64 as u64;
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
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.cycles = cyc; n.pc = 0x802CDDF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cddf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDDF4 => {
                cyc += 12;
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.w32(n.r[28] as u32, n.r[15] as u32);
                n.r[28] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[28] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDF10; return;
                } else {
                    cur_pc = 0x802CDE24;
                }
            }
            0x802CDE24 => {
                cyc += 7;
                n.r[28] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[16] as u32).wrapping_add(0x52)) as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[28] = n.r8((n.r[28] as u32).wrapping_add(0x4)) as u64;
                n.divu(n.r[30] as u32, n.r[28] as u32);
                let b_taken = n.r[28] != 0u64;
                if b_taken {
                    cur_pc = 0x802CDE44;
                } else {
                    cur_pc = 0x802CDE40;
                }
            }
            0x802CDE40 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802CDE40); return;
            }
            0x802CDE44 => {
                cyc += 9;
                n.r[28] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[28] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[15] = n.lo;
                n.r[30] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CDE6C;
                } else {
                    cur_pc = 0x802CDE68;
                }
            }
            0x802CDE68 => {
                cyc += 2;
                n.r[13] = 0x64u64;
                cur_pc = 0x802CDE6C;
            }
            0x802CDE6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDE74u64;
                n.w8(n.r[12] as u32, n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x802BF898; return;
            }
            0x802CDE74 => {
                cyc += 3;
                n.r[1] = 0x64u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDF10; return;
                } else {
                    cur_pc = 0x802CDE80;
                }
            }
            0x802CDE80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDE88u64;
                n.cycles = cyc; n.pc = 0x802BF1F0; return;
            }
            0x802CDE88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDE90u64;
                n.cycles = cyc; n.pc = 0x802C1438; return;
            }
            0x802CDE90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDE98u64;
                n.cycles = cyc; n.pc = 0x802C09B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cde98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDE98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDEA0u64;
                n.cycles = cyc; n.pc = 0x802C0E8C; return;
            }
            0x802CDEA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDEA8u64;
                n.cycles = cyc; n.pc = 0x802BF384; return;
            }
            0x802CDEA8 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802CDEB0;
            }
            0x802CDEB0 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDF00; return;
                } else {
                    cur_pc = 0x802CDEB8;
                }
            }
            0x802CDEB8 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[14] != n.r[11];
                if b_taken {
                    cur_pc = 0x802CDEC8;
                } else {
                    cur_pc = 0x802CDEC4;
                }
            }
            0x802CDEC4 => {
                cyc += 2;
                n.w8((n.r[12] as u32).wrapping_add(0x51), 0u64 as u8);
                cur_pc = 0x802CDEC8;
            }
            0x802CDEC8 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[12] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[5] != n.r[11];
                if b_taken {
                    cur_pc = 0x802CDEF8;
                } else {
                    cur_pc = 0x802CDED4;
                }
            }
            0x802CDED4 => {
                cyc += 7;
                n.r[5] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[5] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CDEF8;
                } else {
                    cur_pc = 0x802CDEF0;
                }
            }
            0x802CDEF0 => {
                cyc += 3;
                n.r[5] = 0x1u64;
                n.w8((n.r[12] as u32).wrapping_add(0x51), n.r[5] as u8);
                cur_pc = 0x802CDEF8;
            }
            0x802CDEF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CDEB0; return; }
                    cur_pc = 0x802CDEB0;
                } else {
                    n.cycles = cyc; n.pc = 0x802CDF00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdf00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDF00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDF08u64;
                n.cycles = cyc; n.pc = 0x802BF668; return;
            }
            0x802CDF08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CDF10u64;
                n.cycles = cyc; n.pc = 0x802BF534; return;
            }
            0x802CDF10 => {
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
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cdf94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CDF94 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CD3), 0u64 as u8);
                n.r[5] = n.r[4];
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[30] = 0x0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CD2), 0u64 as u8);
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x802CDFFC;
            }
            0x802CDFFC => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE054; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

