// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80258F70 {
            if v_pc < 0x802587C4 {
                if v_pc < 0x802583EC {
                    if v_pc < 0x802581BC {
                        if v_pc >= 0x80258018 && v_pc <= 0x8025807C { f_80258018(n); }
                        else                         if v_pc >= 0x802580A4 && v_pc <= 0x80258108 { f_802580a4(n); }
                        else                         if v_pc >= 0x80258130 && v_pc <= 0x80258194 { f_80258130(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802581BC && v_pc <= 0x80258214 { f_802581bc(n); }
                        else                         if v_pc >= 0x80258230 && v_pc <= 0x802582B0 { f_80258230(n); }
                        else                         if v_pc >= 0x802582C4 && v_pc <= 0x8025833C { f_802582c4(n); }
                        else                         if v_pc >= 0x8025834C && v_pc <= 0x802583D8 { f_8025834c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802585C4 {
                        if v_pc >= 0x802583EC && v_pc <= 0x80258434 { f_802583ec(n); }
                        else                         if v_pc >= 0x80258494 && v_pc <= 0x80258500 { f_80258494(n); }
                        else                         if v_pc >= 0x80258508 && v_pc <= 0x8025853C { f_80258508(n); }
                        else                         if v_pc >= 0x80258544 && v_pc <= 0x80258544 { f_80258544(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802585C4 && v_pc <= 0x802585C4 { f_802585c4(n); }
                        else                         if v_pc >= 0x80258644 && v_pc <= 0x80258644 { f_80258644(n); }
                        else                         if v_pc >= 0x802586C4 && v_pc <= 0x802586C4 { f_802586c4(n); }
                        else                         if v_pc >= 0x80258744 && v_pc <= 0x80258744 { f_80258744(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80258B7C {
                    if v_pc < 0x80258990 {
                        if v_pc >= 0x802587C4 && v_pc <= 0x802587C4 { f_802587c4(n); }
                        else                         if v_pc >= 0x80258844 && v_pc <= 0x80258844 { f_80258844(n); }
                        else                         if v_pc >= 0x802588AC && v_pc <= 0x8025892C { f_802588ac(n); }
                        else                         if v_pc >= 0x80258934 && v_pc <= 0x80258934 { f_80258934(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80258990 && v_pc <= 0x80258990 { f_80258990(n); }
                        else                         if v_pc >= 0x802589EC && v_pc <= 0x80258A6C { f_802589ec(n); }
                        else                         if v_pc >= 0x80258A98 && v_pc <= 0x80258B18 { f_80258a98(n); }
                        else                         if v_pc >= 0x80258B34 && v_pc <= 0x80258B78 { f_80258b34(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80258D70 {
                        if v_pc >= 0x80258B7C && v_pc <= 0x80258BF8 { f_80258b7c(n); }
                        else                         if v_pc >= 0x80258BFC && v_pc <= 0x80258C78 { f_80258bfc(n); }
                        else                         if v_pc >= 0x80258C7C && v_pc <= 0x80258D20 { f_80258c7c(n); }
                        else                         if v_pc >= 0x80258D28 && v_pc <= 0x80258D6C { f_80258d28(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80258D70 && v_pc <= 0x80258DEC { f_80258d70(n); }
                        else                         if v_pc >= 0x80258DF0 && v_pc <= 0x80258E6C { f_80258df0(n); }
                        else                         if v_pc >= 0x80258E70 && v_pc <= 0x80258EEC { f_80258e70(n); }
                        else                         if v_pc >= 0x80258EF0 && v_pc <= 0x80258F6C { f_80258ef0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802597E4 {
                if v_pc < 0x80259344 {
                    if v_pc < 0x80259130 {
                        if v_pc >= 0x80258F70 && v_pc <= 0x80258F70 { f_80258f70(n); }
                        else                         if v_pc >= 0x80258FA0 && v_pc <= 0x80258FA0 { f_80258fa0(n); }
                        else                         if v_pc >= 0x80259020 && v_pc <= 0x80259020 { f_80259020(n); }
                        else                         if v_pc >= 0x802590A0 && v_pc <= 0x80259120 { f_802590a0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80259130 && v_pc <= 0x80259130 { f_80259130(n); }
                        else                         if v_pc >= 0x8025918C && v_pc <= 0x802591E4 { f_8025918c(n); }
                        else                         if v_pc >= 0x8025920C && v_pc <= 0x80259278 { f_8025920c(n); }
                        else                         if v_pc >= 0x8025928C && v_pc <= 0x8025933C { f_8025928c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025956C {
                        if v_pc >= 0x80259344 && v_pc <= 0x802593B4 { f_80259344(n); }
                        else                         if v_pc >= 0x802593B8 && v_pc <= 0x80259450 { f_802593b8(n); }
                        else                         if v_pc >= 0x8025946C && v_pc <= 0x8025946C { f_8025946c(n); }
                        else                         if v_pc >= 0x802594EC && v_pc <= 0x802594EC { f_802594ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025956C && v_pc <= 0x802595E0 { f_8025956c(n); }
                        else                         if v_pc >= 0x8025961C && v_pc <= 0x80259694 { f_8025961c(n); }
                        else                         if v_pc >= 0x802596AC && v_pc <= 0x80259718 { f_802596ac(n); }
                        else                         if v_pc >= 0x8025973C && v_pc <= 0x802597D8 { f_8025973c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80259BA8 {
                    if v_pc < 0x802599DC {
                        if v_pc >= 0x802597E4 && v_pc <= 0x80259824 { f_802597e4(n); }
                        else                         if v_pc >= 0x80259880 && v_pc <= 0x802598C8 { f_80259880(n); }
                        else                         if v_pc >= 0x802598DC && v_pc <= 0x802598DC { f_802598dc(n); }
                        else                         if v_pc >= 0x8025995C && v_pc <= 0x8025995C { f_8025995c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802599DC && v_pc <= 0x802599DC { f_802599dc(n); }
                        else                         if v_pc >= 0x80259A0C && v_pc <= 0x80259A0C { f_80259a0c(n); }
                        else                         if v_pc >= 0x80259A8C && v_pc <= 0x80259A8C { f_80259a8c(n); }
                        else                         if v_pc >= 0x80259B0C && v_pc <= 0x80259B64 { f_80259b0c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80259DC8 {
                        if v_pc >= 0x80259BA8 && v_pc <= 0x80259C08 { f_80259ba8(n); }
                        else                         if v_pc >= 0x80259C24 && v_pc <= 0x80259CB0 { f_80259c24(n); }
                        else                         if v_pc >= 0x80259CCC && v_pc <= 0x80259CCC { f_80259ccc(n); }
                        else                         if v_pc >= 0x80259D4C && v_pc <= 0x80259DB8 { f_80259d4c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80259DC8 && v_pc <= 0x80259DC8 { f_80259dc8(n); }
                        else                         if v_pc >= 0x80259E48 && v_pc <= 0x80259EC4 { f_80259e48(n); }
                        else                         if v_pc >= 0x80259EF4 && v_pc <= 0x80259F90 { f_80259ef4(n); }
                        else                         if v_pc >= 0x80259F9C && v_pc <= 0x80259FD8 { f_80259f9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80258018 || nxt > 0x80259FD8 { return; }
    }
}

pub fn f_80258018(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258018 => {
                cyc += 5;
                n.r[8] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[25] = n.r[8] & 0xFFu64;
                n.r[8] = n.r[25];
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80258044;
                } else {
                    cur_pc = 0x8025802C;
                }
            }
            0x8025802C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802580D0; return;
                } else {
                    cur_pc = 0x80258034;
                }
            }
            0x80258034 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025815C; return;
                } else {
                    cur_pc = 0x8025803C;
                }
            }
            0x8025803C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802581E0; return;
                } else {
                    cur_pc = 0x80258044;
                }
            }
            0x80258044 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8025807C;
                } else {
                    cur_pc = 0x80258050;
                }
            }
            0x80258050 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0x500000u64;
                n.r[11] = n.r[11] | 0x4B50u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802580A4; return;
                } else {
                    cur_pc = 0x8025807C;
                }
            }
            0x8025807C => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[4] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0x500000u64;
                n.r[14] = n.r[14] | 0x4340u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802580A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802580a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802580A4 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFC120000u64;
                n.r[24] = n.r[24] | 0x1824u64;
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF330000u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802581E0; return;
                } else {
                    cur_pc = 0x802580D0;
                }
            }
            0x802580D0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80258108;
                } else {
                    cur_pc = 0x802580DC;
                }
            }
            0x802580DC => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0x500000u64;
                n.r[24] = n.r[24] | 0x4B50u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258130; return;
                } else {
                    cur_pc = 0x80258108;
                }
            }
            0x80258108 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4340u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80258130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258130 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFC120000u64;
                n.r[15] = n.r[15] | 0x1824u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFF330000u64;
                n.r[11] = n.r[11] | 0xFFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802581E0; return;
                } else {
                    cur_pc = 0x8025815C;
                }
            }
            0x8025815C => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80258194;
                } else {
                    cur_pc = 0x80258168;
                }
            }
            0x80258168 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB9000000u64;
                n.r[25] = n.r[25] | 0x31Du64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = 0x550000u64;
                n.r[15] = n.r[15] | 0x2230u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802581BC; return;
                } else {
                    cur_pc = 0x80258194;
                }
            }
            0x80258194 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = 0xF0A0000u64;
                n.r[13] = n.r[13] | 0x4000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802581BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802581bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802581BC => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFC120000u64;
                n.r[14] = n.r[14] | 0x7E24u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFF9FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x802581E0;
            }
            0x802581E0 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[25] = 0xA1Eu64;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = 0x141Eu64;
                cur_pc = 0x80258214;
            }
            0x80258214 => {
                cyc += 6;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258230 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[5] as u32);
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1022), n.r[4] as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[15] as u32).wrapping_add(0x1023), 0u64 as u8);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[24] as u32).wrapping_add(0x1000));
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1018), n.r[6] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x101A), n.r[7] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x101C), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x101E), 0u64 as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                cur_pc = 0x802582B0;
            }
            0x802582B0 => {
                cyc += 5;
                n.w16((n.r[11] as u32).wrapping_add(0x1020), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x43CC), n.r[13] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802582c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802582C4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[1] = 0x9u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                let b_taken = n.r[14] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802583D8; return;
                } else {
                    cur_pc = 0x802582F4;
                }
            }
            0x802582F4 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80258304u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABEDC; return;
            }
            0x80258304 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[2] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8025831C;
                } else {
                    cur_pc = 0x80258314;
                }
            }
            0x80258314 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[24] as u8);
                cur_pc = 0x8025831C;
            }
            0x8025831C => {
                cyc += 8;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x2A)) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF8025833Cu64;
                n.r[4] = n.r[25];
                n.cycles = cyc; n.pc = 0x8027EED8; return;
            }
            0x8025833C => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[2] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2D)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802583D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025834C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025834c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025834C => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80258388;
                } else {
                    cur_pc = 0x80258374;
                }
            }
            0x80258374 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x4408)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80258394;
                } else {
                    cur_pc = 0x80258388;
                }
            }
            0x80258388 => {
                cyc += 4;
                n.r[9] = 0x980000u64;
                n.r[9] = n.r[9] | 0x967Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                cur_pc = 0x80258394;
            }
            0x80258394 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802583D8;
                } else {
                    cur_pc = 0x802583A0;
                }
            }
            0x802583A0 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802583D8;
                } else {
                    cur_pc = 0x802583B0;
                }
            }
            0x802583B0 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802583D8;
                } else {
                    cur_pc = 0x802583C0;
                }
            }
            0x802583C0 => {
                cyc += 7;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[24] = 0x2u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4408), n.r[15] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[24] as u8);
                cur_pc = 0x802583D8;
            }
            0x802583D8 => {
                cyc += 5;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802584AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802583EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802583ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802583EC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258494; return;
                } else {
                    cur_pc = 0x80258400;
                }
            }
            0x80258400 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x1004), n.r[11] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80258428;
                } else {
                    cur_pc = 0x80258414;
                }
            }
            0x80258414 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4408)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x1008), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80258434;
                } else {
                    cur_pc = 0x80258428;
                }
            }
            0x80258428 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x1008), n.r[24] as u32);
                cur_pc = 0x80258434;
            }
            0x80258434 => {
                cyc += 24;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x100C), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x1014), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x101C), n.r[8] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w16((n.r[15] as u32).wrapping_add(0x101E), n.r[14] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1020), n.r[24] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x1010), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x1023), n.r[12] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802584A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80258494; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258494(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258494 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                cur_pc = 0x802584A0;
            }
            0x802584A0 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802583EC; return;
                } else {
                    cur_pc = 0x802584AC;
                }
            }
            0x802584AC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802584BC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                cur_pc = 0x802584C4;
            }
            0x802584C4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x802584D0;
            }
            0x802584D0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[24] != n.r[4];
                if b_taken {
                    cur_pc = 0x802584E8;
                } else {
                    cur_pc = 0x802584E0;
                }
            }
            0x802584E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x1008)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802584F8;
                } else {
                    cur_pc = 0x802584E8;
                }
            }
            0x802584E8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802584D0; return; }
                    cur_pc = 0x802584D0;
                } else {
                    cur_pc = 0x802584F8;
                }
            }
            0x802584F8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80258500 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258508 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x80258514;
            }
            0x80258514 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[24] != n.r[4];
                if b_taken {
                    cur_pc = 0x8025852C;
                } else {
                    cur_pc = 0x80258524;
                }
            }
            0x80258524 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x1014)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8025853C;
                } else {
                    cur_pc = 0x8025852C;
                }
            }
            0x8025852C => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80258514; return; }
                    cur_pc = 0x80258514;
                } else {
                    cur_pc = 0x8025853C;
                }
            }
            0x8025853C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258544(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258544 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x50B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = 0x3800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[7] as u32);
                n.r[24] = n.r[24] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8C60)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.cycles = cyc; n.pc = 0x802585C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802585c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802585C4 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x1806u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x51F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[7] = 0x3F800000u64;
                n.r[6] = 0x42340000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0x1C06u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258644(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258644 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x9A)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFED000000u64;
                n.r[10] = 0xF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0xC0FCu64;
                n.r[15] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802586C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802586c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802586C4 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x602u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0xC0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0x300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF480000u64;
                n.r[12] = n.r[12] | 0x3Fu64;
                n.cycles = cyc; n.pc = 0x80258744; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258744(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258744 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0x10000u64;
                n.r[24] = n.r[15] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1u64;
                n.r[24] = 0xFFFFFFFFF60F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0xC0FCu64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802587C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802587c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802587C4 => {
                cyc += 33;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.r[24] = n.r[24] | 0x1402u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0xF0A0000u64;
                n.r[1] = 0x3F800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258844; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258844(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258844 => {
                cyc += 26;
                n.r[14] = 0xFFFFFFFFFCFF0000u64;
                n.r[14] = n.r[14] | 0xFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFD0000u64;
                n.r[8] = n.r[8] | 0xF6FBu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF802588ACu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802588ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802588AC => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0x1030000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x51F0)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB4000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x9A)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x52F0)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[6] = 0x0u64;
                n.fpu_s(7, 16, 10, 0);
                n.r[7] = n.fpu_mfc1(16);
                cur_pc = 0x8025892C;
            }
            0x8025892C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80258934u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258934(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258934 => {
                cyc += 23;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = 0x1020000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x52F0)) as i32 as i64 as u64;
                n.fpu_mtc1(18, 0u32);
                n.r[8] = n.r[25] & n.r[1];
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5270)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFFC2B40000u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80258990u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258990(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258990 => {
                cyc += 23;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0x1000000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5270)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[24] = n.r[15] & n.r[1];
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x52B0)) as i32 as i64 as u64;
                n.r[5] = 0x43340000u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF802589ECu64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802589ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802589EC => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0x1000000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x52B0)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5230)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(7, 18, 16, 0);
                cur_pc = 0x80258A6C;
            }
            0x80258A6C => {
                cyc += 11;
                n.r[5] = n.fpu_mfc1(18);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_s(7, 16, 10, 0);
                n.fpu_s(3, 8, 4, 6);
                n.r[6] = n.fpu_mfc1(16);
                n.fpu_s(7, 10, 8, 0);
                n.r[7] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF80258A98u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258a98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258A98 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0x1000000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5230)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[13] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r[8] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x51F0)) as i32 as i64 as u64;
                n.r[5] = 0x140u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                cur_pc = 0x80258B18;
            }
            0x80258B18 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80258B34u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258b34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258B34 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x50B0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as i32) >> 3) as i64 as u64;
                n.r[9] = 0x61Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[5] = n.r[8];
                n.r[4] = n.r[14];
                n.r[6] = 0x1u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF80258B68u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x80258B68 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80258B78 => {
                cyc += 2;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258B7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258b7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258B7C => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x60), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80258BF8;
            }
            0x80258BF8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80258BFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258BFC => {
                cyc += 32;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = 0x204u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFC110000u64;
                n.r[15] = n.r[15] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF2F0000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x80258C78;
            }
            0x80258C78 => {
                cyc += 2;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258C7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258c7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258C7C => {
                cyc += 25;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFC8C80000u64;
                n.r[13] = n.r[13] | 0xC8C8u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802592B0; return;
                } else {
                    cur_pc = 0x80258CE0;
                }
            }
            0x80258CE0 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0xEA)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259278; return;
                } else {
                    cur_pc = 0x80258D08;
                }
            }
            0x80258D08 => {
                cyc += 4;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xBAu64;
                let b_taken = n.r[6] == n.r[1];
                n.r[1] = 0xBBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258D28; return;
                } else {
                    cur_pc = 0x80258D18;
                }
            }
            0x80258D18 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[1];
                n.r[1] = 0xBCu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258D28; return;
                } else {
                    cur_pc = 0x80258D20;
                }
            }
            0x80258D20 => {
                cyc += 2;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259278; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80258D28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258d28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258D28 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0x320u64;
                n.r[14] = 0x3Cu64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[13] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258D70; return;
                } else {
                    cur_pc = 0x80258D6C;
                }
            }
            0x80258D6C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.cycles = cyc; n.pc = 0x80258D70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258d70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258D70 => {
                cyc += 32;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[10] as u16);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[14] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u16);
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[13] as u16);
                n.r[8] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x3900), n.r[9] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x3902), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                cur_pc = 0x80258DEC;
            }
            0x80258DEC => {
                cyc += 2;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258DF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258df0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258DF0 => {
                cyc += 32;
                n.r[9] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x3904), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x3908), 0u64 as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x390A), 0u64 as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x3900), n.r[13] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x3902), n.r[24] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80258E6C;
            }
            0x80258E6C => {
                cyc += 2;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258E70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258E70 => {
                cyc += 32;
                n.w16((n.r[12] as u32).wrapping_add(0x3904), n.r[9] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = 0x7E0u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x3908), n.r[25] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x390A), 0u64 as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[14] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x3900), n.r[24] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[5] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x3902), n.r[11] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x3904), n.r[9] as u16);
                cur_pc = 0x80258EEC;
            }
            0x80258EEC => {
                cyc += 2;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258EF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258ef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258EF0 => {
                cyc += 32;
                n.r[8] = 0x7E0u64;
                n.r[12] = 0x7E0u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[5] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x3908), n.r[8] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x390A), n.r[12] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[15] = ((n.r[5] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x3900), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x3902), n.r[25] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x3904), n.r[14] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                cur_pc = 0x80258F6C;
            }
            0x80258F6C => {
                cyc += 2;
                n.r[9] = 0x7E0u64;
                n.cycles = cyc; n.pc = 0x80258F70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258f70(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258F70 => {
                cyc += 12;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x3908), 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[5] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x390A), n.r[9] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802590D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80258FA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80258fa0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80258FA0 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFD700000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5330)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF5700000u64;
                n.r[24] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.r[25] = 0x77F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80259020; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259020(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259020 => {
                cyc += 33;
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0xF100u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5680000u64;
                n.r[24] = n.r[24] | 0x1000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0x80000u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802590A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802590a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802590A0 => {
                cyc += 15;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xF0000u64;
                n.r[15] = n.r[15] | 0xC0FCu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u16);
                cur_pc = 0x802590D8;
            }
            0x802590D8 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025918C; return;
                } else {
                    cur_pc = 0x80259110;
                }
            }
            0x80259110 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[1] = 0x19B7u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025918C; return;
                } else {
                    cur_pc = 0x80259120;
                }
            }
            0x80259120 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[1] = 0xF99u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025918C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80259130; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259130(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259130 => {
                cyc += 23;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.r[11] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0x500000u64;
                n.r[12] = n.r[12] | 0x4B50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802591E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025918C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025918c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025918C => {
                cyc += 23;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.r[13] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4340u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x802591E4;
            }
            0x802591E4 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x4300000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025920C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025920c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025920C => {
                cyc += 23;
                n.r[24] = 0x2000000u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x38C0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.r[14] = 0xA1Eu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.r[11] = 0xA0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x141Eu64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80259264;
            }
            0x80259264 => {
                cyc += 6;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x80259278;
            }
            0x80259278 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8025928C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025928c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025928C => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258CE0; return;
                } else {
                    cur_pc = 0x802592B0;
                }
            }
            0x802592B0 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802592F0 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0x8FE7u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFDBFF0000u64;
                cur_pc = 0x80259310;
            }
            0x80259310 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x8080u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259368; return;
                } else {
                    cur_pc = 0x80259324;
                }
            }
            0x80259324 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259368; return;
                } else {
                    cur_pc = 0x8025932C;
                }
            }
            0x8025932C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025933C;
                } else {
                    cur_pc = 0x80259334;
                }
            }
            0x80259334 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259368; return;
                } else {
                    cur_pc = 0x8025933C;
                }
            }
            0x8025933C => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025934C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80259344; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259344 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80259368;
                } else {
                    cur_pc = 0x8025934C;
                }
            }
            0x8025934C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x28u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x32u64;
                if b_taken {
                    cur_pc = 0x80259368;
                } else {
                    cur_pc = 0x80259360;
                }
            }
            0x80259360 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80259378;
                } else {
                    cur_pc = 0x80259368;
                }
            }
            0x80259368 => {
                cyc += 4;
                n.r[9] = 0x200u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5350), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802593B4;
                } else {
                    cur_pc = 0x80259378;
                }
            }
            0x80259378 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x802593A8;
                } else {
                    cur_pc = 0x80259390;
                }
            }
            0x80259390 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802593A8;
                } else {
                    cur_pc = 0x80259398;
                }
            }
            0x80259398 => {
                cyc += 4;
                n.r[12] = 0x9Cu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5350), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x802593B4;
                } else {
                    cur_pc = 0x802593A8;
                }
            }
            0x802593A8 => {
                cyc += 4;
                n.r[13] = 0xACu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5350), n.r[13] as u32);
                cur_pc = 0x802593B4;
            }
            0x802593B4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802593B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802593b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802593B8 => {
                cyc += 21;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5350)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5348), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802593B8; return; }
                    cur_pc = 0x802593B8;
                } else {
                    cur_pc = 0x8025940C;
                }
            }
            0x8025940C => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5350)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5340), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259440u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8025B070; return;
            }
            0x80259440 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259450 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7390), 0u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x738C), 0u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x7388), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025946c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025946C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = 0x204u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802594EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802594ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802594EC => {
                cyc += 33;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB9000000u64;
                n.r[9] = n.r[9] | 0x31Du64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0x500000u64;
                n.r[11] = n.r[11] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFC120000u64;
                n.r[15] = n.r[15] | 0x1824u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF330000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.r[11] = n.r[11] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025956C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025956c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025956C => {
                cyc += 29;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = 0x2000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.r[25] = n.r[25] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802595E0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFED8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[5] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[1] = 0x9u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[4] as u32);
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259648; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025961C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025961c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025961C => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[1] = 0x9u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025961C; return; }
                    cur_pc = 0x8025961C;
                } else {
                    cur_pc = 0x80259648;
                }
            }
            0x80259648 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802597C8; return;
                } else {
                    cur_pc = 0x80259654;
                }
            }
            0x80259654 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[14] as u32);
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802597AC; return;
                } else {
                    cur_pc = 0x8025966C;
                }
            }
            0x8025966C => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[6] = n.r[24];
                n.r[8] = n.lo;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259694u64;
                n.cycles = cyc; n.pc = 0x802597D8; return;
            }
            0x80259694 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[11] as u32);
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025976C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802596AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802596ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802596AC => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802596D4u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802596D4 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025976C; return;
                } else {
                    cur_pc = 0x802596DC;
                }
            }
            0x802596DC => {
                cyc += 15;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r[8];
                n.r[24] = n.lo;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[8] as u32);
                n.r[13] = n.lo;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259718u64;
                n.cycles = cyc; n.pc = 0x802597D8; return;
            }
            0x80259718 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025976C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025973C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025973c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025973C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.multu(n.r[10] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF80259764u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259764 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802596DC; return;
                } else {
                    cur_pc = 0x8025976C;
                }
            }
            0x8025976C => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[14] as u32);
                n.r[6] = n.r[8];
                n.r[15] = n.lo;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259794u64;
                n.cycles = cyc; n.pc = 0x802597D8; return;
            }
            0x80259794 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025966C; return;
                } else {
                    cur_pc = 0x802597AC;
                }
            }
            0x802597AC => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[11] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                let b_taken = (n.r[11] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259654; return;
                } else {
                    cur_pc = 0x802597C8;
                }
            }
            0x802597C8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802597D8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025980C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802597E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802597e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802597E4 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[6] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802597E4; return; }
                    cur_pc = 0x802597E4;
                } else {
                    cur_pc = 0x8025980C;
                }
            }
            0x8025980C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259814 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[15] = n.r16(n.r[5] as u32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259824 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7390)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80260000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF9814)) as i32 as i64 as u64;
                n.r[6] = 0xCu64;
                n.r[5] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259880u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802595E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259880(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259880 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7390)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259B64; return;
                } else {
                    cur_pc = 0x8025989C;
                }
            }
            0x8025989C => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[25] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259A8C; return;
                } else {
                    cur_pc = 0x802598C8;
                }
            }
            0x802598C8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7390)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                let b_taken = n.r[13] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259A0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802598DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802598dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802598DC => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD900000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5900000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0x7080000u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE6000000u64;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = 0x70F0000u64;
                n.r[11] = n.r[11] | 0xF400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8025995C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025995c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025995C => {
                cyc += 33;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5800000u64;
                n.r[10] = n.r[10] | 0x400u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802599DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802599dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802599DC => {
                cyc += 12;
                n.r[9] = 0x70000u64;
                n.r[9] = n.r[9] | 0xC07Cu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259A8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80259A0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259a0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259A0C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFD900000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                n.r[25] = 0x70F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0xF400u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259A8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259a8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259A8C => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0x4300000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.r[24] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259B0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259b0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259B0C => {
                cyc += 22;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.r[15] = 0x141Eu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025989C; return;
                } else {
                    cur_pc = 0x80259B64;
                }
            }
            0x80259B64 => {
                cyc += 17;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7390)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF80259BA8u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259ba8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259BA8 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7390), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259BD4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259BFCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8025946C; return;
            }
            0x80259BFC => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259C08u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259824; return;
            }
            0x80259C08 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259c24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259C24 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = 0x1030000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80259CA4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025946C; return;
            }
            0x80259CA4 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80259CB0u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259824; return;
            }
            0x80259CB0 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259ccc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259CCC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.fpu_w(32, 6, 4);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.fpu_w(32, 10, 8);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.cycles = cyc; n.pc = 0x80259D4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259d4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259D4C => {
                cyc += 27;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[7] as u32);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x7F)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF80259DB8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259EC4; return;
            }
            0x80259DB8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259dc8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259DC8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.fpu_w(32, 6, 4);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.fpu_w(32, 10, 8);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xAF)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xAB)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xB7)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xB3)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xAF)) as u64;
                n.cycles = cyc; n.pc = 0x80259E48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259e48(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259E48 => {
                cyc += 27;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xAB)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xB7)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xB3)) as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[7] as u32);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x7F)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF80259EB4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259EC4; return;
            }
            0x80259EB4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80259EC4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2B), 0u64 as u8);
                let b_taken = n.r[14] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2A), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B054; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80259EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259EF4 => {
                cyc += 3;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B054; return;
                } else {
                    cur_pc = 0x80259F00;
                }
            }
            0x80259F00 => {
                cyc += 6;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259F9C; return;
                } else {
                    cur_pc = 0x80259F18;
                }
            }
            0x80259F18 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80259F64;
                } else {
                    cur_pc = 0x80259F24;
                }
            }
            0x80259F24 => {
                cyc += 4;
                n.r[10] = n.r16(n.r[25] as u32) as u64;
                n.r[1] = 0xFFEu64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x80259F54;
                } else {
                    cur_pc = 0x80259F34;
                }
            }
            0x80259F34 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFEu64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[13] as u32) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80259F34; return; }
                    cur_pc = 0x80259F34;
                } else {
                    cur_pc = 0x80259F54;
                }
            }
            0x80259F54 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80259F9C; return;
                } else {
                    cur_pc = 0x80259F64;
                }
            }
            0x80259F64 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80259F90;
                } else {
                    cur_pc = 0x80259F74;
                }
            }
            0x80259F74 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80259F74; return; }
                    cur_pc = 0x80259F74;
                } else {
                    cur_pc = 0x80259F90;
                }
            }
            0x80259F90 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259F9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80259f9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80259F9C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A050; return;
                } else {
                    cur_pc = 0x80259FA8;
                }
            }
            0x80259FA8 => {
                cyc += 12;
                n.r[24] = n.fpu_cfc1(31);
                n.r[5] = 0x1u64;
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[4] = n.r[15];
                n.fpu_s(36, 6, 4, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A020; return;
                } else {
                    cur_pc = 0x80259FD8;
                }
            }
            0x80259FD8 => {
                cyc += 12;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[5] = 0x1u64;
                n.fpu_s(1, 6, 4, 6);
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_s(36, 6, 6, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

