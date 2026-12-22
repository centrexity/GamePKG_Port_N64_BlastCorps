// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8025109C {
            if v_pc < 0x8025081C {
                if v_pc < 0x80250414 {
                    if v_pc < 0x8025020C {
                        if v_pc >= 0x80250028 && v_pc <= 0x8025009C { f_80250028(n); }
                        else                         if v_pc >= 0x802500A8 && v_pc <= 0x80250154 { f_802500a8(n); }
                        else                         if v_pc >= 0x8025015C && v_pc <= 0x80250200 { f_8025015c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025020C && v_pc <= 0x80250258 { f_8025020c(n); }
                        else                         if v_pc >= 0x8025028C && v_pc <= 0x80250304 { f_8025028c(n); }
                        else                         if v_pc >= 0x80250318 && v_pc <= 0x80250398 { f_80250318(n); }
                        else                         if v_pc >= 0x802503AC && v_pc <= 0x80250400 { f_802503ac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802505D0 {
                        if v_pc >= 0x80250414 && v_pc <= 0x8025049C { f_80250414(n); }
                        else                         if v_pc >= 0x802504B0 && v_pc <= 0x80250500 { f_802504b0(n); }
                        else                         if v_pc >= 0x8025053C && v_pc <= 0x802505BC { f_8025053c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802505D0 && v_pc <= 0x80250638 { f_802505d0(n); }
                        else                         if v_pc >= 0x80250674 && v_pc <= 0x80250704 { f_80250674(n); }
                        else                         if v_pc >= 0x80250710 && v_pc <= 0x80250770 { f_80250710(n); }
                        else                         if v_pc >= 0x8025077C && v_pc <= 0x80250818 { f_8025077c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80250C3C {
                    if v_pc < 0x802509E0 {
                        if v_pc >= 0x8025081C && v_pc <= 0x802508A4 { f_8025081c(n); }
                        else                         if v_pc >= 0x802508B8 && v_pc <= 0x80250938 { f_802508b8(n); }
                        else                         if v_pc >= 0x8025094C && v_pc <= 0x802509CC { f_8025094c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802509E0 && v_pc <= 0x80250A60 { f_802509e0(n); }
                        else                         if v_pc >= 0x80250A74 && v_pc <= 0x80250AF8 { f_80250a74(n); }
                        else                         if v_pc >= 0x80250B0C && v_pc <= 0x80250B8C { f_80250b0c(n); }
                        else                         if v_pc >= 0x80250B90 && v_pc <= 0x80250C38 { f_80250b90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80250E60 {
                        if v_pc >= 0x80250C3C && v_pc <= 0x80250CC0 { f_80250c3c(n); }
                        else                         if v_pc >= 0x80250CC8 && v_pc <= 0x80250D44 { f_80250cc8(n); }
                        else                         if v_pc >= 0x80250D68 && v_pc <= 0x80250DF0 { f_80250d68(n); }
                        else                         if v_pc >= 0x80250E0C && v_pc <= 0x80250E58 { f_80250e0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80250E60 && v_pc <= 0x80250EE0 { f_80250e60(n); }
                        else                         if v_pc >= 0x80250EF8 && v_pc <= 0x80250F80 { f_80250ef8(n); }
                        else                         if v_pc >= 0x80250F88 && v_pc <= 0x80250FD0 { f_80250f88(n); }
                        else                         if v_pc >= 0x80251014 && v_pc <= 0x80251058 { f_80251014(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80251888 {
                if v_pc < 0x80251464 {
                    if v_pc < 0x80251234 {
                        if v_pc >= 0x8025109C && v_pc <= 0x802510E0 { f_8025109c(n); }
                        else                         if v_pc >= 0x80251124 && v_pc <= 0x80251168 { f_80251124(n); }
                        else                         if v_pc >= 0x802511AC && v_pc <= 0x802511F4 { f_802511ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80251234 && v_pc <= 0x80251278 { f_80251234(n); }
                        else                         if v_pc >= 0x802512BC && v_pc <= 0x80251300 { f_802512bc(n); }
                        else                         if v_pc >= 0x80251348 && v_pc <= 0x80251390 { f_80251348(n); }
                        else                         if v_pc >= 0x802513D4 && v_pc <= 0x8025144C { f_802513d4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80251634 {
                        if v_pc >= 0x80251464 && v_pc <= 0x80251500 { f_80251464(n); }
                        else                         if v_pc >= 0x8025150C && v_pc <= 0x80251580 { f_8025150c(n); }
                        else                         if v_pc >= 0x80251598 && v_pc <= 0x80251618 { f_80251598(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80251634 && v_pc <= 0x802516D8 { f_80251634(n); }
                        else                         if v_pc >= 0x802516E0 && v_pc <= 0x8025175C { f_802516e0(n); }
                        else                         if v_pc >= 0x80251760 && v_pc <= 0x802517D8 { f_80251760(n); }
                        else                         if v_pc >= 0x80251804 && v_pc <= 0x80251858 { f_80251804(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80251C84 {
                    if v_pc < 0x80251A18 {
                        if v_pc >= 0x80251888 && v_pc <= 0x8025190C { f_80251888(n); }
                        else                         if v_pc >= 0x80251910 && v_pc <= 0x80251994 { f_80251910(n); }
                        else                         if v_pc >= 0x80251998 && v_pc <= 0x802519C0 { f_80251998(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80251A18 && v_pc <= 0x80251AAC { f_80251a18(n); }
                        else                         if v_pc >= 0x80251AC4 && v_pc <= 0x80251B50 { f_80251ac4(n); }
                        else                         if v_pc >= 0x80251B68 && v_pc <= 0x80251BD4 { f_80251b68(n); }
                        else                         if v_pc >= 0x80251BDC && v_pc <= 0x80251C44 { f_80251bdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80251E68 {
                        if v_pc >= 0x80251C84 && v_pc <= 0x80251C84 { f_80251c84(n); }
                        else                         if v_pc >= 0x80251CB8 && v_pc <= 0x80251D38 { f_80251cb8(n); }
                        else                         if v_pc >= 0x80251D4C && v_pc <= 0x80251D98 { f_80251d4c(n); }
                        else                         if v_pc >= 0x80251DF0 && v_pc <= 0x80251E58 { f_80251df0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80251E68 && v_pc <= 0x80251EDC { f_80251e68(n); }
                        else                         if v_pc >= 0x80251EF4 && v_pc <= 0x80251F34 { f_80251ef4(n); }
                        else                         if v_pc >= 0x80251F68 && v_pc <= 0x80251FE8 { f_80251f68(n); }
                        else                         if v_pc >= 0x80251FFC && v_pc <= 0x80251FFC { f_80251ffc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80250028 || nxt > 0x80251FFC { return; }
    }
}

pub fn f_80250028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250028 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x5E)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250148; return;
                } else {
                    cur_pc = 0x80250034;
                }
            }
            0x80250034 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80250058;
                } else {
                    cur_pc = 0x80250040;
                }
            }
            0x80250040 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802500A8; return;
                } else {
                    cur_pc = 0x80250048;
                }
            }
            0x80250048 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802500F8; return;
                } else {
                    cur_pc = 0x80250050;
                }
            }
            0x80250050 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    cur_pc = 0x80250058;
                }
            }
            0x80250058 => {
                cyc += 17;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025009Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x446C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8025009C => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802500A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802500a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802500A8 => {
                cyc += 17;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802500ECu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4470)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802500EC => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    cur_pc = 0x802500F8;
                }
            }
            0x802500F8 => {
                cyc += 17;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025013Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4474)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8025013C => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    cur_pc = 0x80250148;
                }
            }
            0x80250148 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025016C; return;
                } else {
                    cur_pc = 0x80250154;
                }
            }
            0x80250154 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802501BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025015C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025015c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025015C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025020C; return;
                } else {
                    cur_pc = 0x80250164;
                }
            }
            0x80250164 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    cur_pc = 0x8025016C;
                }
            }
            0x8025016C => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802501B0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4490)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802501B0 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    cur_pc = 0x802501BC;
                }
            }
            0x802501BC => {
                cyc += 17;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80250200u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4494)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80250200 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250258; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025020C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025020c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025020C => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80250250u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4498)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80250250 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x80250258;
            }
            0x80250258 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = 0x2000000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8025028C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025028c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025028C => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FCC4; return;
                } else {
                    cur_pc = 0x802502CC;
                }
            }
            0x802502CC => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802502EC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D6)) as u64;
                cur_pc = 0x802502F4;
            }
            0x802502F4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802507B8; return;
                } else {
                    cur_pc = 0x80250304;
                }
            }
            0x80250304 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x81u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802507B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250318 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[25] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 6, 4);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.fpu_s(7, 8, 6, 0);
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(3, 18, 10, 16);
                n.fpu_w(32, 8, 6);
                n.fpu_s(7, 10, 8, 0);
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_w(32, 10, 8);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.r[5] = n.fpu_mfc1(4);
                n.fpu_d(3, 4, 16, 18);
                n.fpu_s(7, 16, 10, 0);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(32, 6, 4, 0);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[6] = n.fpu_mfc1(6);
                cur_pc = 0x80250398;
            }
            0x80250398 => {
                cyc += 5;
                n.fpu_d(3, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF802503ACu64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802503ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802503AC => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(10);
                n.r[6] = n.fpu_mfc1(10);
                n.r[7] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF802503CCu64;
                n.cycles = cyc; n.pc = 0x802D5A80; return;
            }
            0x802503CC => {
                cyc += 5;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[6] = n.r[10];
                n.r[31] = 0xFFFFFFFF802503E0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802503E0 => {
                cyc += 8;
                n.fpu_mtc1(16, 0u32);
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4AB4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF80250400u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80250400 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF80250414u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250414(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250414 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 4, 18);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 4, 0);
                n.fpu_w(32, 4, 18);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_d(3, 10, 6, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_w(32, 4, 18);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_d(3, 10, 6, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[5] = n.fpu_mfc1(16);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_d(3, 10, 6, 8);
                n.r[6] = n.fpu_mfc1(16);
                n.fpu_d(32, 16, 10, 0);
                n.r[7] = n.fpu_mfc1(16);
                cur_pc = 0x80250494;
            }
            0x80250494 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025049Cu64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x8025049C => {
                cyc += 5;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[6] = n.r[15];
                n.r[31] = 0xFFFFFFFF802504B0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802504b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802504B0 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1500)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802504E0u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802504E0 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4456)) as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025053C; return;
                } else {
                    cur_pc = 0x80250500;
                }
            }
            0x80250500 => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4456)) as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80250500; return; }
                    cur_pc = 0x80250500;
                } else {
                    n.cycles = cyc; n.pc = 0x8025053C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025053c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025053C => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x1004)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[15] as u16);
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x1008)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u16);
                n.r[9] = n.r32((n.r[14] as u32).wrapping_add(0x100C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.fpu_w(32, 18, 18);
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[10] as u16);
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(18);
                cur_pc = 0x802505BC;
            }
            0x802505BC => {
                cyc += 5;
                n.fpu_w(32, 6, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF802505D0u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802505d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802505D0 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(8);
                n.r[6] = n.fpu_mfc1(8);
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF802505F0u64;
                n.cycles = cyc; n.pc = 0x802D5A80; return;
            }
            0x802505F0 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF80250604u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x80250604 => {
                cyc += 8;
                n.fpu_mtc1(10, 0u32);
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4AB4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF80250624u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80250624 => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = n.r[13];
                n.r[31] = 0xFFFFFFFF80250638u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x80250638 => {
                cyc += 15;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_mtc1(18, n.r[24] as u32);
                n.fpu_mtc1(4, n.r[25] as u32);
                n.fpu_w(32, 16, 16);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 18);
                n.r[5] = n.fpu_mfc1(16);
                n.fpu_w(32, 4, 4);
                n.r[6] = n.fpu_mfc1(18);
                n.r[7] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80250674u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250674(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250674 => {
                cyc += 5;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r[14];
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF80250688u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x80250688 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1540)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802506B8u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802506B8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AC0)) as u64;
                let b_taken = n.r[11] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250710; return;
                } else {
                    cur_pc = 0x802506C8;
                }
            }
            0x802506C8 => {
                cyc += 15;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7818));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(1, 16, 8, 10);
                n.fpu_mtc1(7, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(32, 18, 16, 0);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.fpu_d(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250710; return;
                } else {
                    cur_pc = 0x80250704;
                }
            }
            0x80250704 => {
                cyc += 4;
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.cycles = cyc; n.pc = 0x80250710; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250710(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250710 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(50, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025077C; return;
                } else {
                    cur_pc = 0x80250734;
                }
            }
            0x80250734 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AC0)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025077C; return;
                } else {
                    cur_pc = 0x80250744;
                }
            }
            0x80250744 => {
                cyc += 11;
                n.r[8] = 0x60000u64;
                n.r[8] = n.r[8] | 0x1A80u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF80250770u64;
                n.r[7] = 0x13u64;
                n.cycles = cyc; n.pc = 0x802AC61C; return;
            }
            0x80250770 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AC0), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x8025077C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025077c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025077C => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4AB4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4AB8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(0, 8, 4, 6);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4AB4));
                n.r[1] = 0x40080000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x4AB8));
                cur_pc = 0x802507B8;
            }
            0x802507B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802507C8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x38));
                n.r[31] = 0xFFFFFFFF802507ECu64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80255190; return;
            }
            0x802507EC => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x469B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250824; return;
                } else {
                    cur_pc = 0x802507FC;
                }
            }
            0x802507FC => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[25] & 0x600u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025081C; return;
                } else {
                    cur_pc = 0x80250818;
                }
            }
            0x80250818 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250824; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250820; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025081c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025081C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x80250820;
            }
            0x80250820 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x469B), 0u64 as u8);
                cur_pc = 0x80250824;
            }
            0x80250824 => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4AC1)) as u64;
                n.r[15] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[15];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80250880;
                } else {
                    cur_pc = 0x8025083C;
                }
            }
            0x8025083C => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0u64;
                n.r[16] = 0x0u64;
                n.r[1] = 0x0u64;
                n.r[13] = n.r[11] & 0x940u64;
                n.r[16] = n.r[16] ^ n.r[13];
                n.r[1] = n.r[1] ^ n.r[12];
                n.r[16] = n.r[16] | n.r[1];
                n.r[16] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[10] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[16] != 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80250880;
                } else {
                    cur_pc = 0x80250870;
                }
            }
            0x80250870 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x469B)) as u64;
                n.r[14] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[14];
                cur_pc = 0x80250880;
            }
            0x80250880 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x95), n.r[16] as u8);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802508A4;
                } else {
                    cur_pc = 0x80250898;
                }
            }
            0x80250898 => {
                cyc += 3;
                n.r[1] = 0x8u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802508F0; return;
                } else {
                    cur_pc = 0x802508A4;
                }
            }
            0x802508A4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x4Bu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250918; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802508B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802508b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802508B8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80250918;
                } else {
                    cur_pc = 0x802508CC;
                }
            }
            0x802508CC => {
                cyc += 9;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x740C)) as u64;
                n.r[1] = 0x14Du64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80250918;
                } else {
                    cur_pc = 0x802508F0;
                }
            }
            0x802508F0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x998)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80250908;
                } else {
                    cur_pc = 0x80250900;
                }
            }
            0x80250900 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[12] as u8);
                cur_pc = 0x80250908;
            }
            0x80250908 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x998), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80250938;
                } else {
                    cur_pc = 0x80250918;
                }
            }
            0x80250918 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x998)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80250930;
                } else {
                    cur_pc = 0x80250928;
                }
            }
            0x80250928 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[24] as u8);
                cur_pc = 0x80250930;
            }
            0x80250930 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x998), 0u64 as u8);
                cur_pc = 0x80250938;
            }
            0x80250938 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x49u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802509AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025094C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025094c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025094C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802509AC;
                } else {
                    cur_pc = 0x80250960;
                }
            }
            0x80250960 => {
                cyc += 9;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x740C)) as u64;
                n.r[1] = 0x130u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802509AC;
                } else {
                    cur_pc = 0x80250984;
                }
            }
            0x80250984 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x996)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8025099C;
                } else {
                    cur_pc = 0x80250994;
                }
            }
            0x80250994 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[11] as u8);
                cur_pc = 0x8025099C;
            }
            0x8025099C => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x996), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x802509CC;
                } else {
                    cur_pc = 0x802509AC;
                }
            }
            0x802509AC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x996)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802509C4;
                } else {
                    cur_pc = 0x802509BC;
                }
            }
            0x802509BC => {
                cyc += 3;
                n.r[14] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[14] as u8);
                cur_pc = 0x802509C4;
            }
            0x802509C4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x996), 0u64 as u8);
                cur_pc = 0x802509CC;
            }
            0x802509CC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x4Du64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250A40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802509E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802509e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802509E0 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80250A40;
                } else {
                    cur_pc = 0x802509F4;
                }
            }
            0x802509F4 => {
                cyc += 9;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x740C)) as u64;
                n.r[1] = 0x164u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x80250A40;
                } else {
                    cur_pc = 0x80250A18;
                }
            }
            0x80250A18 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x997)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80250A30;
                } else {
                    cur_pc = 0x80250A28;
                }
            }
            0x80250A28 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[10] as u8);
                cur_pc = 0x80250A30;
            }
            0x80250A30 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x997), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x80250A60;
                } else {
                    cur_pc = 0x80250A40;
                }
            }
            0x80250A40 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x997)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80250A58;
                } else {
                    cur_pc = 0x80250A50;
                }
            }
            0x80250A50 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[13] as u8);
                cur_pc = 0x80250A58;
            }
            0x80250A58 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x997), 0u64 as u8);
                cur_pc = 0x80250A60;
            }
            0x80250A60 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x58u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250ACC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250A74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250a74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250A74 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x80250ACC;
                } else {
                    cur_pc = 0x80250A88;
                }
            }
            0x80250A88 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4410)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80250ACC;
                } else {
                    cur_pc = 0x80250A98;
                }
            }
            0x80250A98 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80250ABC;
                } else {
                    cur_pc = 0x80250AA8;
                }
            }
            0x80250AA8 => {
                cyc += 6;
                n.r[8] = 0x1u64;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[8] as u8);
                cur_pc = 0x80250ABC;
            }
            0x80250ABC => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A85), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80250AF8;
                } else {
                    cur_pc = 0x80250ACC;
                }
            }
            0x80250ACC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80250AF0;
                } else {
                    cur_pc = 0x80250ADC;
                }
            }
            0x80250ADC => {
                cyc += 6;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[12] as u8);
                cur_pc = 0x80250AF0;
            }
            0x80250AF0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A85), 0u64 as u8);
                cur_pc = 0x80250AF8;
            }
            0x80250AF8 => {
                cyc += 5;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x95)) as u64;
                n.r[14] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[14];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250B34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250B0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250b0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250B0C => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[16] = 0x100u64;
                n.r[1] = 0x0u64;
                n.r[16] = n.r[16] ^ n.r[25];
                n.r[1] = n.r[1] ^ n.r[24];
                n.r[16] = n.r[16] | n.r[1];
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                cur_pc = 0x80250B34;
            }
            0x80250B34 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4412)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D6)) as u64;
                n.r[8] = n.r[9] | n.r[16];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[10] = if n.r[15] < 0x2u64 { 1 } else { 0 };
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[8] as u8);
                n.r[12] = n.r[11] | n.r[10];
                let b_taken = n.r[13] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250BB4; return;
                } else {
                    cur_pc = 0x80250B6C;
                }
            }
            0x80250B6C => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & 0x1000u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x600u64;
                if b_taken {
                    cur_pc = 0x80250B8C;
                } else {
                    cur_pc = 0x80250B88;
                }
            }
            0x80250B88 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250BB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250B90; return;
                }
            }
            0x80250B8C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.cycles = cyc; n.pc = 0x80250B90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250b90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250B90 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x7810));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x780C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x7808));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xF8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xF4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D68; return;
                } else {
                    cur_pc = 0x80250BB4;
                }
            }
            0x80250BB4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80250BEC;
                } else {
                    cur_pc = 0x80250BC8;
                }
            }
            0x80250BC8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x4Du64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x4Bu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C3C; return;
                } else {
                    cur_pc = 0x80250BDC;
                }
            }
            0x80250BDC => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x49u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C3C; return;
                } else {
                    cur_pc = 0x80250BE4;
                }
            }
            0x80250BE4 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C3C; return;
                } else {
                    cur_pc = 0x80250BEC;
                }
            }
            0x80250BEC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80250C20;
                } else {
                    cur_pc = 0x80250BFC;
                }
            }
            0x80250BFC => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0x1000u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x600u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C3C; return;
                } else {
                    cur_pc = 0x80250C18;
                }
            }
            0x80250C18 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C3C; return;
                } else {
                    cur_pc = 0x80250C20;
                }
            }
            0x80250C20 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C64; return;
                } else {
                    cur_pc = 0x80250C38;
                }
            }
            0x80250C38 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250C64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250C40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250c3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250C3C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x80250C40;
            }
            0x80250C40 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7804));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x7800));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x77FC));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xF8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xF4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D68; return;
                } else {
                    cur_pc = 0x80250C64;
                }
            }
            0x80250C64 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[25] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80250C84;
                } else {
                    cur_pc = 0x80250C80;
                }
            }
            0x80250C80 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x80250CAC;
                } else {
                    cur_pc = 0x80250C88;
                }
            }
            0x80250C84 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x80250C88;
            }
            0x80250C88 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x77F8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x77F4));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x77F0));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xF8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xF4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D68; return;
                } else {
                    cur_pc = 0x80250CAC;
                }
            }
            0x80250CAC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250CC8; return;
                } else {
                    cur_pc = 0x80250CC0;
                }
            }
            0x80250CC0 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250CC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250cc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250CC8 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80250D0C;
                } else {
                    cur_pc = 0x80250CE0;
                }
            }
            0x80250CE0 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x80250D0C;
                } else {
                    cur_pc = 0x80250CE8;
                }
            }
            0x80250CE8 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x77EC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x77E8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x77E4));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xF8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xF4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D68; return;
                } else {
                    cur_pc = 0x80250D0C;
                }
            }
            0x80250D0C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x9u64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0x3F000000u64;
                if b_taken {
                    cur_pc = 0x80250D44;
                } else {
                    cur_pc = 0x80250D20;
                }
            }
            0x80250D20 => {
                cyc += 9;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x77E0));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xF8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xF4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250D68; return;
                } else {
                    cur_pc = 0x80250D44;
                }
            }
            0x80250D44 => {
                cyc += 10;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x77DC));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xF8));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xF4));
                n.cycles = cyc; n.pc = 0x80250D68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250d68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250D68 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x77D8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x77D4));
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x77D0));
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xF0));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xEC));
                let b_taken = n.r[14] != 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xE8));
                if b_taken {
                    cur_pc = 0x80250DF0;
                } else {
                    cur_pc = 0x80250DA0;
                }
            }
            0x80250DA0 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80250DF0;
                } else {
                    cur_pc = 0x80250DAC;
                }
            }
            0x80250DAC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x3Bu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x80250DF0;
                } else {
                    cur_pc = 0x80250DC0;
                }
            }
            0x80250DC0 => {
                cyc += 13;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xF8));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xF4));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xF0));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xE8));
                cur_pc = 0x80250DF0;
            }
            0x80250DF0 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250E18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250E0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250e0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250E0C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250EA0; return;
                } else {
                    cur_pc = 0x80250E18;
                }
            }
            0x80250E18 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80250E28;
                } else {
                    cur_pc = 0x80250E20;
                }
            }
            0x80250E20 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250E70; return;
                } else {
                    cur_pc = 0x80250E28;
                }
            }
            0x80250E28 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x80250E38;
                } else {
                    cur_pc = 0x80250E30;
                }
            }
            0x80250E30 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250E70; return;
                } else {
                    cur_pc = 0x80250E38;
                }
            }
            0x80250E38 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x80250E48;
                } else {
                    cur_pc = 0x80250E40;
                }
            }
            0x80250E40 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250E70; return;
                } else {
                    cur_pc = 0x80250E48;
                }
            }
            0x80250E48 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x80250E58;
                } else {
                    cur_pc = 0x80250E50;
                }
            }
            0x80250E50 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250EA0; return;
                } else {
                    cur_pc = 0x80250E58;
                }
            }
            0x80250E58 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250E68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250E60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250e60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250E60 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x80250EA0;
                } else {
                    cur_pc = 0x80250E68;
                }
            }
            0x80250E68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80250ED0;
                } else {
                    cur_pc = 0x80250E70;
                }
            }
            0x80250E70 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80250E90;
                } else {
                    cur_pc = 0x80250E80;
                }
            }
            0x80250E80 => {
                cyc += 4;
                n.r[10] = 0xFDu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509E), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x80250EE0;
                } else {
                    cur_pc = 0x80250E90;
                }
            }
            0x80250E90 => {
                cyc += 4;
                n.r[12] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509E), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x80250EE0;
                } else {
                    cur_pc = 0x80250EA0;
                }
            }
            0x80250EA0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80250EC0;
                } else {
                    cur_pc = 0x80250EB0;
                }
            }
            0x80250EB0 => {
                cyc += 4;
                n.r[11] = 0xFDu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509E), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x80250EE0;
                } else {
                    cur_pc = 0x80250EC0;
                }
            }
            0x80250EC0 => {
                cyc += 4;
                n.r[14] = 0xFEu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509E), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x80250EE0;
                } else {
                    cur_pc = 0x80250ED0;
                }
            }
            0x80250ED0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509E), n.r[15] as u16);
                cur_pc = 0x80250EE0;
            }
            0x80250EE0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x49EC)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250F08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250EF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250EF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80250F00u64;
                n.cycles = cyc; n.pc = 0x802A56C4; return;
            }
            0x80250F00 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), n.r[2] as u32);
                cur_pc = 0x80250F08;
            }
            0x80250F08 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x2u64;
                if b_taken {
                    cur_pc = 0x80250F2C;
                } else {
                    cur_pc = 0x80250F24;
                }
            }
            0x80250F24 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80250F3C;
                } else {
                    cur_pc = 0x80250F2C;
                }
            }
            0x80250F2C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80250F4C;
                } else {
                    cur_pc = 0x80250F3C;
                }
            }
            0x80250F3C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x49EC)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80250F64;
                } else {
                    cur_pc = 0x80250F4C;
                }
            }
            0x80250F4C => {
                cyc += 6;
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xCC), 0u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80250F64;
                }
            }
            0x80250F64 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x509E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (254i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250F90; return;
                } else {
                    cur_pc = 0x80250F78;
                }
            }
            0x80250F78 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251464; return;
                } else {
                    cur_pc = 0x80250F80;
                }
            }
            0x80250F80 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251418; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80250F88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80250f88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80250F88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80250F90;
                }
            }
            0x80250F90 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (19i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFDu64;
                if b_taken {
                    cur_pc = 0x80250FAC;
                } else {
                    cur_pc = 0x80250F9C;
                }
            }
            0x80250F9C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802514BC; return;
                } else {
                    cur_pc = 0x80250FA4;
                }
            }
            0x80250FA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80250FAC;
                }
            }
            0x80250FAC => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80250FB8;
                }
            }
            0x80250FB8 => {
                cyc += 6;
                n.r[14] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x77CC)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80250FD0 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xEBu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[24] as u16);
                n.r[15] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[8] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251014 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xF5u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[11] as u16);
                n.r[10] = 0x9u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFFFFFFFF79u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[12] as u16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251058;
                }
            }
            0x80251058 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xEBu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[9] as u16);
                n.r[13] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[25] as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025109C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025109c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025109C => {
                cyc += 17;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x14Fu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[15] as u16);
                n.r[14] = 0x7u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[24] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x802510E0;
                }
            }
            0x802510E0 => {
                cyc += 17;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x131u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[10] as u16);
                n.r[8] = 0x7u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[11] as u16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251124; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251124 => {
                cyc += 17;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x145u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[13] as u16);
                n.r[12] = 0x7u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[9] as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251168;
                }
            }
            0x80251168 => {
                cyc += 17;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x13Bu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[14] as u16);
                n.r[25] = 0x7u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[15] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802511AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802511ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802511AC => {
                cyc += 18;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0x3E8u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x87u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[10] as u16);
                n.r[24] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFFFFFFFFABu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[24] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[11] as u16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x802511F4;
                }
            }
            0x802511F4 => {
                cyc += 16;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0x1388u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), 0u64 as u16);
                n.r[12] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), 0u64 as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251234; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251234(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251234 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xCDu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[25] as u16);
                n.r[9] = 0x9u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFFFFFFFF97u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[14] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251278;
                }
            }
            0x80251278 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xEBu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[24] as u16);
                n.r[15] = 0x9u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[8] as u16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802512BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802512bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802512BC => {
                cyc += 17;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xEBu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[11] as u16);
                n.r[10] = 0x7u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[12] as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251300;
                }
            }
            0x80251300 => {
                cyc += 18;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0x7D0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x91u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[25] as u16);
                n.r[13] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFABu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[14] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251348; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251348 => {
                cyc += 18;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0x258u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x91u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[8] as u16);
                n.r[15] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFFFFFFFFABu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[10] as u16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251390;
                }
            }
            0x80251390 => {
                cyc += 17;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xCDu64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[12] as u16);
                n.r[11] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFFFFFFFF5Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[11] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[13] as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802513D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802513d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802513D4 => {
                cyc += 17;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41700000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x55u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), n.r[25] as u16);
                n.r[9] = 0x14u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFE7u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), n.r[14] as u16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x80251418;
                }
            }
            0x80251418 => {
                cyc += 11;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = 0xBu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[8] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8025144C;
                } else {
                    cur_pc = 0x80251444;
                }
            }
            0x80251444 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8025144C;
            }
            0x8025144C => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[8] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251464; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251464(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251464 => {
                cyc += 22;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0xCD6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x443E), n.r[12] as u16);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0xCD8)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), 0u64 as u16);
                n.r[10] = 0xBu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), 0u64 as u16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025152C; return;
                } else {
                    cur_pc = 0x802514BC;
                }
            }
            0x802514BC => {
                cyc += 15;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x99C), 0u32);
                n.r[13] = 0xBu64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[25] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80251500;
                } else {
                    cur_pc = 0x802514F8;
                }
            }
            0x802514F8 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80251500;
            }
            0x80251500 => {
                cyc += 3;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[25] as u16);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[15] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251514; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025150C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025150c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025150C => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80251514;
            }
            0x80251514 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x443E), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A72), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A74), 0u64 as u16);
                cur_pc = 0x8025152C;
            }
            0x8025152C => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80251564;
                } else {
                    cur_pc = 0x80251544;
                }
            }
            0x80251544 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80251564;
                } else {
                    cur_pc = 0x8025154C;
                }
            }
            0x8025154C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[10] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80251560;
                } else {
                    cur_pc = 0x80251558;
                }
            }
            0x80251558 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80251560;
            }
            0x80251560 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                cur_pc = 0x80251564;
            }
            0x80251564 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x4A72)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80251580;
                } else {
                    cur_pc = 0x8025157C;
                }
            }
            0x8025157C => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[12] as u16);
                cur_pc = 0x80251580;
            }
            0x80251580 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x4A74)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025159C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251598; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251598 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[9] as u16);
                cur_pc = 0x8025159C;
            }
            0x8025159C => {
                cyc += 3;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802515EC;
                } else {
                    cur_pc = 0x802515A8;
                }
            }
            0x802515A8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802515EC;
                } else {
                    cur_pc = 0x802515B8;
                }
            }
            0x802515B8 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x802515EC;
                } else {
                    cur_pc = 0x802515C8;
                }
            }
            0x802515C8 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x106u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025163C; return;
                } else {
                    cur_pc = 0x802515E4;
                }
            }
            0x802515E4 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025163C; return;
                } else {
                    cur_pc = 0x802515EC;
                }
            }
            0x802515EC => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802516B0; return;
                } else {
                    cur_pc = 0x802515F8;
                }
            }
            0x802515F8 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC1D)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802516B0; return;
                } else {
                    cur_pc = 0x80251608;
                }
            }
            0x80251608 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802516B0; return;
                } else {
                    cur_pc = 0x80251618;
                }
            }
            0x80251618 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x106u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025163C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251634; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251634 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802516B0;
                } else {
                    cur_pc = 0x8025163C;
                }
            }
            0x8025163C => {
                cyc += 10;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4444));
                n.fpu_mtc1(8, n.r[8] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(60, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80251674;
                } else {
                    cur_pc = 0x80251664;
                }
            }
            0x80251664 => {
                cyc += 5;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 18, 6, 16);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4444));
                cur_pc = 0x80251674;
            }
            0x80251674 => {
                cyc += 10;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4444));
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251760; return;
                } else {
                    cur_pc = 0x8025169C;
                }
            }
            0x8025169C => {
                cyc += 5;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 16, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4444));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251760; return;
                } else {
                    cur_pc = 0x802516B0;
                }
            }
            0x802516B0 => {
                cyc += 10;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x4444));
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(60, 0, 18, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251708; return;
                } else {
                    cur_pc = 0x802516D8;
                }
            }
            0x802516D8 => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) > 0;
                n.r[1] = 0x41200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251708; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802516E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802516e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802516E0 => {
                cyc += 9;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 16, 4, 6);
                n.fpu_s(0, 8, 18, 16);
                n.fpu_s(60, 0, 10, 8);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4444));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80251708;
                } else {
                    cur_pc = 0x80251704;
                }
            }
            0x80251704 => {
                cyc += 2;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4444));
                cur_pc = 0x80251708;
            }
            0x80251708 => {
                cyc += 10;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x96)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4444));
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_w(32, 18, 6);
                n.fpu_s(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251760; return;
                } else {
                    cur_pc = 0x80251730;
                }
            }
            0x80251730 => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) < 0;
                n.r[1] = 0x41200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251760; return;
                } else {
                    cur_pc = 0x80251738;
                }
            }
            0x80251738 => {
                cyc += 9;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 10, 16, 8);
                n.fpu_s(1, 6, 4, 10);
                n.fpu_s(60, 0, 6, 18);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4444));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251760; return;
                } else {
                    cur_pc = 0x8025175C;
                }
            }
            0x8025175C => {
                cyc += 2;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4444));
                n.cycles = cyc; n.pc = 0x80251760; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251760 => {
                cyc += 15;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_w(32, 8, 16);
                n.fpu_s(1, 10, 8, 4);
                n.fpu_s(33, 6, 10, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xD0));
                n.fpu_d(60, 0, 6, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802517B4;
                } else {
                    cur_pc = 0x8025179C;
                }
            }
            0x8025179C => {
                cyc += 7;
                n.fpu_mtc1(17, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(1, 8, 16, 6);
                n.fpu_d(32, 4, 8, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xD0));
                cur_pc = 0x802517B4;
            }
            0x802517B4 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xD0));
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802518C4; return;
                } else {
                    cur_pc = 0x802517D8;
                }
            }
            0x802517D8 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_w(32, 4, 8);
                n.fpu_s(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251858; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251804; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251804(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251804 => {
                cyc += 11;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 18, 6, 10);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7780));
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    cur_pc = 0x80251830;
                }
            }
            0x80251830 => {
                cyc += 8;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x7778));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(1, 10, 16, 6);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_s(60, 0, 4, 18);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    cur_pc = 0x80251850;
                }
            }
            0x80251850 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x4448));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    cur_pc = 0x80251858;
                }
            }
            0x80251858 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 6, 8, 16);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_d(60, 0, 10, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251888; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251888(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251888 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7770));
                n.fpu_mtc1(6, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 8, 10, 4);
                n.fpu_w(32, 18, 6);
                n.fpu_d(32, 16, 8, 0);
                n.fpu_s(60, 0, 16, 18);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4448));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    cur_pc = 0x802518BC;
                }
            }
            0x802518BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025195C; return;
                } else {
                    cur_pc = 0x802518C4;
                }
            }
            0x802518C4 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 8, 4);
                n.fpu_s(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251910; return;
                } else {
                    cur_pc = 0x802518F0;
                }
            }
            0x802518F0 => {
                cyc += 7;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 16, 10, 6);
                n.fpu_s(60, 0, 16, 8);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4448));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251910; return;
                } else {
                    cur_pc = 0x8025190C;
                }
            }
            0x8025190C => {
                cyc += 2;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4448));
                n.cycles = cyc; n.pc = 0x80251910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251910(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251910 => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_w(32, 10, 4);
                n.fpu_s(60, 0, 18, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8025195C;
                } else {
                    cur_pc = 0x8025193C;
                }
            }
            0x8025193C => {
                cyc += 7;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 16, 18, 6);
                n.fpu_s(60, 0, 10, 16);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4448));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x8025195C;
                } else {
                    cur_pc = 0x80251958;
                }
            }
            0x80251958 => {
                cyc += 2;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4448));
                cur_pc = 0x8025195C;
            }
            0x8025195C => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0x44800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(13, 4, 8, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[8] = n.fpu_mfc1(4);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7768));
                n.r[9] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[11] = n.r[10] & 0x3FFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251998; return;
                } else {
                    cur_pc = 0x8025198C;
                }
            }
            0x8025198C => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251998; return;
                } else {
                    cur_pc = 0x80251994;
                }
            }
            0x80251994 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80251998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251998(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251998 => {
                cyc += 10;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xE2), n.r[11] as u16);
                n.fpu_w(32, 6, 18);
                n.fpu_s(3, 10, 6, 16);
                n.fpu_s(33, 8, 10, 0);
                n.fpu_d(2, 18, 8, 4);
                n.r[31] = 0xFFFFFFFF802519C0u64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            0x802519C0 => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xE2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4444));
                n.r[1] = 0x44800000u64;
                n.fpu_w(32, 16, 6);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_s(2, 8, 16, 10);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 16, 6);
                n.fpu_s(2, 4, 0, 8);
                n.fpu_s(3, 8, 16, 10);
                n.fpu_s(13, 18, 4, 0);
                n.r[24] = n.fpu_mfc1(18);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7760));
                n.w16((n.r[29] as u32).wrapping_add(0xDE), n.r[24] as u16);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(2, 6, 4, 18);
                n.r[31] = 0xFFFFFFFF80251A18u64;
                n.fpu_d(32, 12, 6, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251a18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251A18 => {
                cyc += 16;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4444));
                n.fpu_mtc1(16, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 10, 16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4448));
                n.fpu_s(2, 4, 10, 8);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(62, 0, 10, 16);
                n.fpu_s(2, 18, 0, 4);
                n.fpu_s(13, 6, 18, 0);
                n.r[10] = n.fpu_mfc1(6);
                let b_taken = !n.fpu_cond();
                n.w16((n.r[29] as u32).wrapping_add(0xE0), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x80251A88;
                } else {
                    cur_pc = 0x80251A58;
                }
            }
            0x80251A58 => {
                cyc += 7;
                n.r[1] = 0x44800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(60, 0, 16, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80251A88;
                } else {
                    cur_pc = 0x80251A74;
                }
            }
            0x80251A74 => {
                cyc += 6;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xDE)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[13] as u32);
                cur_pc = 0x80251A88;
            }
            0x80251A88 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0x44800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(62, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x45000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251AD8; return;
                } else {
                    cur_pc = 0x80251AAC;
                }
            }
            0x80251AAC => {
                cyc += 6;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251AD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251AC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251ac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251AC4 => {
                cyc += 6;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xE0)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xDE)) as i16 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[14] as u32);
                cur_pc = 0x80251AD8;
            }
            0x80251AD8 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0x45000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(62, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x45400000u64;
                if b_taken {
                    cur_pc = 0x80251B2C;
                } else {
                    cur_pc = 0x80251AFC;
                }
            }
            0x80251AFC => {
                cyc += 6;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80251B2C;
                } else {
                    cur_pc = 0x80251B14;
                }
            }
            0x80251B14 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xE0)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xDE)) as i16 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[8] as u32);
                cur_pc = 0x80251B2C;
            }
            0x80251B2C => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0x45400000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(62, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x45800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251B7C; return;
                } else {
                    cur_pc = 0x80251B50;
                }
            }
            0x80251B50 => {
                cyc += 6;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251B7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251B68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251b68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251B68 => {
                cyc += 6;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xDE)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xE0)) as i16 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[13] as u32);
                cur_pc = 0x80251B7C;
            }
            0x80251B7C => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80251BA4;
                } else {
                    cur_pc = 0x80251B98;
                }
            }
            0x80251B98 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252734; return;
                } else {
                    cur_pc = 0x80251BA4;
                }
            }
            0x80251BA4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80251BB4;
                } else {
                    cur_pc = 0x80251BAC;
                }
            }
            0x80251BAC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251DF0; return;
                } else {
                    cur_pc = 0x80251BB4;
                }
            }
            0x80251BB4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80251BC4;
                } else {
                    cur_pc = 0x80251BBC;
                }
            }
            0x80251BBC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251C0C; return;
                } else {
                    cur_pc = 0x80251BC4;
                }
            }
            0x80251BC4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x80251BD4;
                } else {
                    cur_pc = 0x80251BCC;
                }
            }
            0x80251BCC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025248C; return;
                } else {
                    cur_pc = 0x80251BD4;
                }
            }
            0x80251BD4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251BE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251BDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251bdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251BDC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802525E0; return;
                } else {
                    cur_pc = 0x80251BE4;
                }
            }
            0x80251BE4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x80251BF4;
                } else {
                    cur_pc = 0x80251BEC;
                }
            }
            0x80251BEC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252734; return;
                } else {
                    cur_pc = 0x80251BF4;
                }
            }
            0x80251BF4 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x80251C04;
                } else {
                    cur_pc = 0x80251BFC;
                }
            }
            0x80251BFC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252920; return;
                } else {
                    cur_pc = 0x80251C04;
                }
            }
            0x80251C04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025297C; return;
                } else {
                    cur_pc = 0x80251C0C;
                }
            }
            0x80251C0C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251D98; return;
                } else {
                    cur_pc = 0x80251C1C;
                }
            }
            0x80251C1C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80251C44;
                } else {
                    cur_pc = 0x80251C2C;
                }
            }
            0x80251C2C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x3298)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251C84; return;
                } else {
                    cur_pc = 0x80251C44;
                }
            }
            0x80251C44 => {
                cyc += 17;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3298)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x509C)) as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[24] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x80251C84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251c84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251C84 => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x7758));
                n.fpu_w(32, 10, 16);
                n.fpu_s(3, 4, 10, 8);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(2, 16, 18, 6);
                n.r[31] = 0xFFFFFFFF80251CB8u64;
                n.fpu_d(32, 12, 16, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251cb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251CB8 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 0, 4);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(16, n.r[11] as u32);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 10);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xDAC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_s(1, 6, 8, 18);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.fpu_s(0, 4, 6, 10);
                n.fpu_w(32, 16, 18);
                n.fpu_s(13, 8, 4, 0);
                n.r[13] = n.fpu_mfc1(8);
                n.r[14] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[25] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7750));
                cur_pc = 0x80251D38;
            }
            0x80251D38 => {
                cyc += 5;
                n.fpu_s(3, 10, 16, 6);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 18, 4, 8);
                n.r[31] = 0xFFFFFFFF80251D4Cu64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251d4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251D4C => {
                cyc += 19;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 0, 10);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(18, n.r[10] as u32);
                n.fpu_w(32, 6, 16);
                n.fpu_w(32, 16, 18);
                n.fpu_s(1, 8, 6, 4);
                n.fpu_s(0, 10, 8, 16);
                n.fpu_s(13, 6, 10, 0);
                n.r[12] = n.fpu_mfc1(6);
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80251D98;
                }
            }
            0x80251D98 => {
                cyc += 22;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A78)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x61A8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[9] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1B58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251DF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251df0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251DF0 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x41u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80251E14;
                } else {
                    cur_pc = 0x80251E04;
                }
            }
            0x80251E04 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x80251E58;
                } else {
                    cur_pc = 0x80251E0C;
                }
            }
            0x80251E0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80251E14;
                }
            }
            0x80251E14 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80251E30;
                } else {
                    cur_pc = 0x80251E20;
                }
            }
            0x80251E20 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802523DC; return;
                } else {
                    cur_pc = 0x80251E28;
                }
            }
            0x80251E28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80251E30;
                }
            }
            0x80251E30 => {
                cyc += 4;
                n.r[15] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x20u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80251E40;
                }
            }
            0x80251E40 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x7748)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80251E58 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251EB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251E68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251e68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251E68 => {
                cyc += 21;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[10] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[25] as u32);
                cur_pc = 0x80251EB8;
            }
            0x80251EB8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252044; return;
                } else {
                    cur_pc = 0x80251EC8;
                }
            }
            0x80251EC8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251EF4; return;
                } else {
                    cur_pc = 0x80251EDC;
                }
            }
            0x80251EDC => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3298)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80251F34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80251EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251EF4 => {
                cyc += 17;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x3298)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x509C)) as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[8] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[10] as u16);
                cur_pc = 0x80251F34;
            }
            0x80251F34 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x76C8));
                n.fpu_w(32, 18, 4);
                n.fpu_s(3, 16, 18, 8);
                n.fpu_s(33, 10, 16, 0);
                n.fpu_d(2, 4, 10, 6);
                n.r[31] = 0xFFFFFFFF80251F68u64;
                n.fpu_d(32, 12, 4, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251f68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251F68 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 0, 16);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xDAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.fpu_w(32, 18, 4);
                n.fpu_s(1, 6, 8, 10);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.fpu_s(0, 16, 6, 18);
                n.fpu_w(32, 4, 10);
                n.fpu_s(13, 8, 16, 0);
                n.r[15] = n.fpu_mfc1(8);
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[9] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x76C0));
                cur_pc = 0x80251FE8;
            }
            0x80251FE8 => {
                cyc += 5;
                n.fpu_s(3, 18, 4, 6);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(2, 10, 16, 8);
                n.r[31] = 0xFFFFFFFF80251FFCu64;
                n.fpu_d(32, 12, 10, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80251ffc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80251FFC => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 0, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_w(32, 4, 10);
                n.fpu_s(1, 8, 6, 16);
                n.fpu_s(0, 18, 8, 4);
                n.fpu_s(13, 6, 18, 0);
                n.r[14] = n.fpu_mfc1(6);
                n.r[15] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80252044; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

