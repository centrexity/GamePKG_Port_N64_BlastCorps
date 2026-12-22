// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80262FD8 {
            if v_pc < 0x8026278C {
                if v_pc < 0x802623A0 {
                    if v_pc < 0x802621F4 {
                        if v_pc >= 0x80262008 && v_pc <= 0x8026209C { f_80262008(n); }
                        else                         if v_pc >= 0x802620BC && v_pc <= 0x80262150 { f_802620bc(n); }
                        else                         if v_pc >= 0x8026215C && v_pc <= 0x802621DC { f_8026215c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802621F4 && v_pc <= 0x8026228C { f_802621f4(n); }
                        else                         if v_pc >= 0x80262298 && v_pc <= 0x80262318 { f_80262298(n); }
                        else                         if v_pc >= 0x80262320 && v_pc <= 0x80262394 { f_80262320(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80262524 {
                        if v_pc >= 0x802623A0 && v_pc <= 0x802623F4 { f_802623a0(n); }
                        else                         if v_pc >= 0x802623FC && v_pc <= 0x80262474 { f_802623fc(n); }
                        else                         if v_pc >= 0x8026247C && v_pc <= 0x80262510 { f_8026247c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80262524 && v_pc <= 0x802625A0 { f_80262524(n); }
                        else                         if v_pc >= 0x802625C0 && v_pc <= 0x80262640 { f_802625c0(n); }
                        else                         if v_pc >= 0x80262658 && v_pc <= 0x802626D0 { f_80262658(n); }
                        else                         if v_pc >= 0x802626E0 && v_pc <= 0x80262778 { f_802626e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80262BFC {
                    if v_pc < 0x80262968 {
                        if v_pc >= 0x8026278C && v_pc <= 0x80262824 { f_8026278c(n); }
                        else                         if v_pc >= 0x8026282C && v_pc <= 0x802628A4 { f_8026282c(n); }
                        else                         if v_pc >= 0x802628D8 && v_pc <= 0x80262954 { f_802628d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80262968 && v_pc <= 0x802629F4 { f_80262968(n); }
                        else                         if v_pc >= 0x80262A14 && v_pc <= 0x80262A3C { f_80262a14(n); }
                        else                         if v_pc >= 0x80262AB0 && v_pc <= 0x80262B4C { f_80262ab0(n); }
                        else                         if v_pc >= 0x80262B60 && v_pc <= 0x80262BF4 { f_80262b60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80262DB0 {
                        if v_pc >= 0x80262BFC && v_pc <= 0x80262C88 { f_80262bfc(n); }
                        else                         if v_pc >= 0x80262CA0 && v_pc <= 0x80262D08 { f_80262ca0(n); }
                        else                         if v_pc >= 0x80262D10 && v_pc <= 0x80262DA8 { f_80262d10(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80262DB0 && v_pc <= 0x80262E3C { f_80262db0(n); }
                        else                         if v_pc >= 0x80262E4C && v_pc <= 0x80262EE0 { f_80262e4c(n); }
                        else                         if v_pc >= 0x80262EF0 && v_pc <= 0x80262F74 { f_80262ef0(n); }
                        else                         if v_pc >= 0x80262F7C && v_pc <= 0x80262FD0 { f_80262f7c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80263884 {
                if v_pc < 0x802633F8 {
                    if v_pc < 0x802631B8 {
                        if v_pc >= 0x80262FD8 && v_pc <= 0x8026306C { f_80262fd8(n); }
                        else                         if v_pc >= 0x80263078 && v_pc <= 0x80263100 { f_80263078(n); }
                        else                         if v_pc >= 0x8026310C && v_pc <= 0x802631A8 { f_8026310c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802631B8 && v_pc <= 0x80263248 { f_802631b8(n); }
                        else                         if v_pc >= 0x80263258 && v_pc <= 0x802632D8 { f_80263258(n); }
                        else                         if v_pc >= 0x802632EC && v_pc <= 0x80263388 { f_802632ec(n); }
                        else                         if v_pc >= 0x80263394 && v_pc <= 0x802633E8 { f_80263394(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802635E4 {
                        if v_pc >= 0x802633F8 && v_pc <= 0x80263444 { f_802633f8(n); }
                        else                         if v_pc >= 0x80263498 && v_pc <= 0x80263530 { f_80263498(n); }
                        else                         if v_pc >= 0x8026353C && v_pc <= 0x802635A0 { f_8026353c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802635E4 && v_pc <= 0x8026366C { f_802635e4(n); }
                        else                         if v_pc >= 0x80263698 && v_pc <= 0x80263734 { f_80263698(n); }
                        else                         if v_pc >= 0x8026373C && v_pc <= 0x802637B4 { f_8026373c(n); }
                        else                         if v_pc >= 0x802637E4 && v_pc <= 0x80263870 { f_802637e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80263CD4 {
                    if v_pc < 0x80263A5C {
                        if v_pc >= 0x80263884 && v_pc <= 0x80263900 { f_80263884(n); }
                        else                         if v_pc >= 0x80263920 && v_pc <= 0x802639A8 { f_80263920(n); }
                        else                         if v_pc >= 0x802639B4 && v_pc <= 0x80263A50 { f_802639b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80263A5C && v_pc <= 0x80263AE4 { f_80263a5c(n); }
                        else                         if v_pc >= 0x80263AFC && v_pc <= 0x80263BA0 { f_80263afc(n); }
                        else                         if v_pc >= 0x80263BA8 && v_pc <= 0x80263C44 { f_80263ba8(n); }
                        else                         if v_pc >= 0x80263C4C && v_pc <= 0x80263CCC { f_80263c4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80263E24 {
                        if v_pc >= 0x80263CD4 && v_pc <= 0x80263D44 { f_80263cd4(n); }
                        else                         if v_pc >= 0x80263D4C && v_pc <= 0x80263DB0 { f_80263d4c(n); }
                        else                         if v_pc >= 0x80263DB8 && v_pc <= 0x80263E1C { f_80263db8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80263E24 && v_pc <= 0x80263EC0 { f_80263e24(n); }
                        else                         if v_pc >= 0x80263ED8 && v_pc <= 0x80263F34 { f_80263ed8(n); }
                        else                         if v_pc >= 0x80263F48 && v_pc <= 0x80263FBC { f_80263f48(n); }
                        else                         if v_pc >= 0x80263FC4 && v_pc <= 0x80263FC4 { f_80263fc4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80262008 || nxt > 0x80263FC4 { return; }
    }
}

pub fn f_80262008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262008 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6C30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7730), n.r[15] as u8);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262040u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.cycles = cyc; n.pc = 0x80260C20; return;
            }
            0x80262040 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262050 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80360000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7708)) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026205C => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x714C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                let b_taken = n.r[25] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802620EC; return;
                } else {
                    cur_pc = 0x8026209C;
                }
            }
            0x8026209C => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (5i64) { 1 } else { 0 };
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802620EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802620BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802620bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802620BC => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x714C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026209C; return;
                } else {
                    cur_pc = 0x802620EC;
                }
            }
            0x802620EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802620F4u64;
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x802620F4 => {
                cyc += 17;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.divu(n.r[16] as u32, n.r[10] as u32);
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.hi;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x714C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8026213C;
                } else {
                    cur_pc = 0x80262138;
                }
            }
            0x80262138 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80262138); return;
            }
            0x8026213C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262150 => {
                cyc += 4;
                n.r[1] = 0x42340000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8026215C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026215c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026215C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x4438));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.w8((n.r[1] as u32).wrapping_add(0x7C10), 0u64 as u8);
                cur_pc = 0x80262174;
            }
            0x80262174 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x70D0)) as u64;
                let b_taken = n.r[15] != n.r[4];
                n.r[1] = 0x42A00000u64;
                if b_taken {
                    cur_pc = 0x802621A8;
                } else {
                    cur_pc = 0x8026218C;
                }
            }
            0x8026218C => {
                cyc += 7;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x1u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4438));
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C10), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x802621B4;
                } else {
                    cur_pc = 0x802621A8;
                }
            }
            0x802621A8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x802621B4;
            }
            0x802621B4 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802621D4;
                } else {
                    cur_pc = 0x802621C4;
                }
            }
            0x802621C4 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x7C10)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80262174; return; }
                    cur_pc = 0x80262174;
                } else {
                    cur_pc = 0x802621D4;
                }
            }
            0x802621D4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802621DC => {
                cyc += 7;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[14] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802621F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802621f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802621F4 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD14), n.r[8] as u32);
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD10), n.r[10] as u32);
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0xD0C), n.r[12] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262238 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x3), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x138), 0u64 as u8);
                cur_pc = 0x80262250;
            }
            0x80262250 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7098)) as u64;
                let b_taken = n.r[24] != n.r[4];
                if b_taken {
                    cur_pc = 0x80262280;
                } else {
                    cur_pc = 0x80262274;
                }
            }
            0x80262274 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x8026228C;
                } else {
                    cur_pc = 0x80262280;
                }
            }
            0x80262280 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x8026228C;
            }
            0x8026228C => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802622A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262298; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262298(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262298 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262250; return;
                } else {
                    cur_pc = 0x802622A4;
                }
            }
            0x802622A4 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80262318;
                } else {
                    cur_pc = 0x802622B0;
                }
            }
            0x802622B0 => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8F68)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x138), n.r[13] as u8);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x150), n.r[9] as u32);
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x14C), n.r[11] as u32);
                n.r[12] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x148), n.r[13] as u32);
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x144), n.r[15] as u32);
                cur_pc = 0x80262318;
            }
            0x80262318 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262320 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x32), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x31), 0u64 as u8);
                cur_pc = 0x80262340;
            }
            0x80262340 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x708C)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x8026236C;
                } else {
                    cur_pc = 0x80262360;
                }
            }
            0x80262360 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x31), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80262378;
                } else {
                    cur_pc = 0x8026236C;
                }
            }
            0x8026236C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                cur_pc = 0x80262378;
            }
            0x80262378 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80262394;
                } else {
                    cur_pc = 0x80262384;
                }
            }
            0x80262384 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80262340; return; }
                    cur_pc = 0x80262340;
                } else {
                    cur_pc = 0x80262394;
                }
            }
            0x80262394 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802623F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802623A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802623a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802623A0 => {
                cyc += 21;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8F74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4410), n.r[14] as u8);
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4404), n.r[10] as u32);
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4408), n.r[12] as u32);
                n.r[13] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x440C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802623FC; return;
                } else {
                    cur_pc = 0x802623F4;
                }
            }
            0x802623F4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4410), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802623FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802623fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802623FC => {
                cyc += 31;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C04), n.r[9] as u32);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C10), n.r[11] as u32);
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C14), n.r[8] as u32);
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x38)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4424), n.r[13] as u8);
                n.r[14] = n.r32((n.r[9] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4428), n.r[15] as u32);
                n.r[24] = n.r16((n.r[9] as u32).wrapping_add(0x40)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80262474;
            }
            0x80262474 => {
                cyc += 3;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x442C), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x8026247C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026247c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026247C => {
                cyc += 13;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0x42)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4430), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BC0), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BC4), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD8), 0u64 as u16);
                n.r[1] = if n.r[16] < 0x41u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x802624C0;
                } else {
                    cur_pc = 0x802624B0;
                }
            }
            0x802624B0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x80262504;
                } else {
                    cur_pc = 0x802624B8;
                }
            }
            0x802624B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026254C; return;
                } else {
                    cur_pc = 0x802624C0;
                }
            }
            0x802624C0 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x802624DC;
                } else {
                    cur_pc = 0x802624CC;
                }
            }
            0x802624CC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262538; return;
                } else {
                    cur_pc = 0x802624D4;
                }
            }
            0x802624D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026254C; return;
                } else {
                    cur_pc = 0x802624DC;
                }
            }
            0x802624DC => {
                cyc += 4;
                n.r[8] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x20u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026254C; return;
                } else {
                    cur_pc = 0x802624EC;
                }
            }
            0x802624EC => {
                cyc += 6;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[1] as u32).wrapping_sub(0x6C08)) as i32 as i64 as u64;
                let j_tgt = n.r[8] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262504 => {
                cyc += 3;
                n.r[13] = 0x6u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026254C; return;
                } else {
                    cur_pc = 0x80262510;
                }
            }
            0x80262510 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262524u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026FA38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262524(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262524 => {
                cyc += 5;
                n.r[14] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[2] as u8);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD8), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x8026254C;
                } else {
                    cur_pc = 0x80262538;
                }
            }
            0x80262538 => {
                cyc += 6;
                n.r[15] = 0x9u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[15] as u8);
                n.w16((n.r[1] as u32).wrapping_add(0x7BD8), n.r[24] as u16);
                cur_pc = 0x8026254C;
            }
            0x8026254C => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0x6u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026258C;
                } else {
                    cur_pc = 0x8026255C;
                }
            }
            0x8026255C => {
                cyc += 13;
                n.r[25] = 0x6u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD8), n.r[25] as u16);
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x6064)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF9F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C08), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x32), 0u64 as u8);
                n.w32((n.r[1] as u32).wrapping_add(0x7C0C), n.r[11] as u32);
                cur_pc = 0x8026258C;
            }
            0x8026258C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262690; return;
                } else {
                    cur_pc = 0x802625A0;
                }
            }
            0x802625A0 => {
                cyc += 8;
                n.r[8] = 0x6B0000u64;
                n.r[13] = 0x6A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x32B0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8DA0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[12] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262658; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802625C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802625c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802625C0 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262658; return;
                } else {
                    cur_pc = 0x802625D8;
                }
            }
            0x802625D8 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262658; return;
                } else {
                    cur_pc = 0x802625E0;
                }
            }
            0x802625E0 => {
                cyc += 9;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = 0xAu64;
                n.r[31] = 0xFFFFFFFF80262604u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80262604 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x80262608;
            }
            0x80262608 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 15) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BE0), n.r[8] as u32);
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80262608; return; }
                    cur_pc = 0x80262608;
                } else {
                    cur_pc = 0x80262640;
                }
            }
            0x80262640 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80262658; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262658 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80262680;
                } else {
                    cur_pc = 0x80262670;
                }
            }
            0x80262670 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80262680;
                } else {
                    cur_pc = 0x80262678;
                }
            }
            0x80262678 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x80262698;
                } else {
                    cur_pc = 0x80262680;
                }
            }
            0x80262680 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x80262698;
                } else {
                    cur_pc = 0x80262690;
                }
            }
            0x80262690 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), 0u64 as u16);
                cur_pc = 0x80262698;
            }
            0x80262698 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C01), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C00), 0u64 as u8);
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802626D0;
                } else {
                    cur_pc = 0x802626BC;
                }
            }
            0x802626BC => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802626D0;
                } else {
                    cur_pc = 0x802626C8;
                }
            }
            0x802626C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802626E0; return;
                } else {
                    cur_pc = 0x802626D0;
                }
            }
            0x802626D0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFE), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802626E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802626e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802626E0 => {
                cyc += 19;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x706C)) as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BCC), n.r[25] as u32);
                n.r[1] = 0x20u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80262778;
                } else {
                    cur_pc = 0x8026272C;
                }
            }
            0x8026272C => {
                cyc += 16;
                n.w32((n.r[1] as u32).wrapping_add(0x7BD0), 0u32);
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x2D)) as u64;
                n.r[7] = n.r8((n.r[25] as u32).wrapping_add(0x2C)) as u64;
                n.r[6] = n.r8((n.r[25] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x28));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 4, 0);
                n.r[4] = ((n.r[25] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 6, 8);
                n.r[5] = 0u64;
                n.fpu_d(32, 16, 10, 0);
                n.r[31] = 0xFFFFFFFF8026276Cu64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x8026276C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BD4), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802627D0; return;
                } else {
                    cur_pc = 0x80262778;
                }
            }
            0x80262778 => {
                cyc += 5;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BD0), 0u32);
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802627C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026278C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026278c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026278C => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7BCC)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x2D)) as u64;
                n.r[6] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = n.r8((n.r[9] as u32).wrapping_add(0x2C)) as u64;
                n.r[5] = 0u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF802627BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x802627BC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BD4), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802627D0;
                } else {
                    cur_pc = 0x802627C8;
                }
            }
            0x802627C8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BCC), 0u32);
                cur_pc = 0x802627D0;
            }
            0x802627D0 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x440u64;
                if b_taken {
                    cur_pc = 0x802627F4;
                } else {
                    cur_pc = 0x802627EC;
                }
            }
            0x802627EC => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80262824;
                } else {
                    cur_pc = 0x802627F4;
                }
            }
            0x802627F4 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x7BF6)) as u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x36)) as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7BB0)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8026281Cu64;
                n.r[5] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            0x8026281C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026282C; return;
                } else {
                    cur_pc = 0x80262824;
                }
            }
            0x80262824 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7B54), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8026282C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026282c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026282C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262840 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7BC0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7BC4)) as i32 as i64 as u64;
                cur_pc = 0x80262864;
            }
            0x80262864 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                let b_taken = n.r[25] == n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262B98; return;
                } else {
                    cur_pc = 0x8026287C;
                }
            }
            0x8026287C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262B98; return;
                } else {
                    cur_pc = 0x8026288C;
                }
            }
            0x8026288C => {
                cyc += 6;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[1] as u32).wrapping_sub(0x6B88)) as i32 as i64 as u64;
                let j_tgt = n.r[9] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802628A4 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7C68)) as i32 as i64 as u64;
                n.r[10] = 0xFFFu64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7CB8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFu64;
                n.w16(n.r[13] as u32, n.r[12] as u16);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x41u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802628E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802628D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802628d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802628D8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802629A8; return;
                } else {
                    cur_pc = 0x802628E0;
                }
            }
            0x802628E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x802628E8;
                }
            }
            0x802628E8 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80262904;
                } else {
                    cur_pc = 0x802628F4;
                }
            }
            0x802628F4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A1C; return;
                } else {
                    cur_pc = 0x802628FC;
                }
            }
            0x802628FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x80262904;
                }
            }
            0x80262904 => {
                cyc += 4;
                n.r[14] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x1Fu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x80262914;
                }
            }
            0x80262914 => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x6B74)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026292C => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF92B0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026294Cu64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x8026294C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x80262954;
                }
            }
            0x80262954 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x34u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262984; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262968; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262968(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262968 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF92C4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026297Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x8026297C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x80262984;
                }
            }
            0x80262984 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF92D8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802629A0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802629A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x802629A8;
                }
            }
            0x802629A8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802629D8;
                } else {
                    cur_pc = 0x802629BC;
                }
            }
            0x802629BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF92E8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802629D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802629D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x802629D8;
                }
            }
            0x802629D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF92FC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802629ECu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802629EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262A3C; return;
                } else {
                    cur_pc = 0x802629F4;
                }
            }
            0x802629F4 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9310)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262A14u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262a14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262A14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262A3C;
                } else {
                    cur_pc = 0x80262A1C;
                }
            }
            0x80262A1C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9324)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262A3Cu64;
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80262A3C => {
                cyc += 29;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[1] = 0x258u64;
                n.r[7] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x36)) as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[12] as u16);
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = 0xAu64;
                n.r[24] = n.r[12] & 0xFFFFu64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                n.r[1] = 0x3Cu64;
                n.r[25] = n.r[24] ^ 0x1u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[15] = n.hi;
                n.r[25] = if 0u64 < n.r[25] { 1 } else { 0 };
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0xFFFFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x6060)) as u64;
                n.r[6] = n.r[12] & 0xFFFFu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9334)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262AB0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262ab0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262AB0 => {
                cyc += 22;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x3FC), n.r[9] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7C40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x418), n.r[10] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7C68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x400), n.r[14] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7CB8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x41C), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80262B08u64;
                n.r[4] = 0x8009u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80262B08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262B10u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x80262B10 => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF80262B28u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262B28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262B98; return;
                } else {
                    cur_pc = 0x80262B30;
                }
            }
            0x80262B30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x96u64;
                n.r[31] = 0xFFFFFFFF80262B44u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262B44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262B98; return;
                } else {
                    cur_pc = 0x80262B4C;
                }
            }
            0x80262B4C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x96u64;
                n.r[31] = 0xFFFFFFFF80262B60u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262b60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262B60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262B98;
                } else {
                    cur_pc = 0x80262B68;
                }
            }
            0x80262B68 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x96u64;
                n.r[31] = 0xFFFFFFFF80262B7Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262B7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262B98;
                } else {
                    cur_pc = 0x80262B84;
                }
            }
            0x80262B84 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x99u64;
                n.r[31] = 0xFFFFFFFF80262B98u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262B98 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BC4), n.r[15] as u32);
                n.r[1] = 0x4u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80262BE0;
                } else {
                    cur_pc = 0x80262BB0;
                }
            }
            0x80262BB0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x56F4)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    cur_pc = 0x80262BE0;
                } else {
                    cur_pc = 0x80262BC8;
                }
            }
            0x80262BC8 => {
                cyc += 7;
                n.r[10] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x4u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                cur_pc = 0x80262BE0;
            }
            0x80262BE0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262BF4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D7)) as u64;
                n.cycles = cyc; n.pc = 0x80262BFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262BFC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                if b_taken {
                    cur_pc = 0x80262C88;
                } else {
                    cur_pc = 0x80262C0C;
                }
            }
            0x80262C0C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80262C88;
                } else {
                    cur_pc = 0x80262C1C;
                }
            }
            0x80262C1C => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262C34u64;
                n.r[4] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x80262C34 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80262C54;
                } else {
                    cur_pc = 0x80262C4C;
                }
            }
            0x80262C4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[9];
                if b_taken {
                    cur_pc = 0x80262C70;
                } else {
                    cur_pc = 0x80262C54;
                }
            }
            0x80262C54 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262C6Cu64;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x80262C6C => {
                cyc += 2;
                n.r[16] = n.r[2];
                cur_pc = 0x80262C70;
            }
            0x80262C70 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x36)) as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BF6), n.r[14] as u16);
                cur_pc = 0x80262C88;
            }
            0x80262C88 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x7BF6)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7BB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262CA0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262CA0 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                let b_taken = n.r[24] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80262CC8;
                } else {
                    cur_pc = 0x80262CBC;
                }
            }
            0x80262CBC => {
                cyc += 3;
                n.r[1] = 0x2000u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80262CE0;
                } else {
                    cur_pc = 0x80262CC8;
                }
            }
            0x80262CC8 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x4000000u64;
                if b_taken {
                    cur_pc = 0x80262CD8;
                } else {
                    cur_pc = 0x80262CD0;
                }
            }
            0x80262CD0 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80262CF0;
                } else {
                    cur_pc = 0x80262CD8;
                }
            }
            0x80262CD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262DB0; return;
                } else {
                    cur_pc = 0x80262CE0;
                }
            }
            0x80262CE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262CE8u64;
                n.cycles = cyc; n.pc = 0x80262840; return;
            }
            0x80262CE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262CF0;
                }
            }
            0x80262CF0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262D00;
                }
            }
            0x80262D00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262D08u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80262D08 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262D10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262d10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262D10 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262D24;
                }
            }
            0x80262D24 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80262D74;
                } else {
                    cur_pc = 0x80262D54;
                }
            }
            0x80262D54 => {
                cyc += 6;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80262D74;
                } else {
                    cur_pc = 0x80262D6C;
                }
            }
            0x80262D6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80262D78;
                } else {
                    cur_pc = 0x80262D74;
                }
            }
            0x80262D74 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80262D78;
            }
            0x80262D78 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80262D98;
                } else {
                    cur_pc = 0x80262D80;
                }
            }
            0x80262D80 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x8000000u64;
                n.r[31] = 0xFFFFFFFF80262D90u64;
                n.r[6] = 0x3E800000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x80262D90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262D98;
                }
            }
            0x80262D98 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x40u64;
                n.r[31] = 0xFFFFFFFF80262DA8u64;
                n.r[6] = 0x3E800000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x80262DA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262DB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262db0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262DB0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7BF6)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80262DD0;
                } else {
                    cur_pc = 0x80262DC0;
                }
            }
            0x80262DC0 => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x80262E3C;
                } else {
                    cur_pc = 0x80262DD0;
                }
            }
            0x80262DD0 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7BF6)) as u64;
                n.r[1] = 0xAu64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BF4), n.r[24] as u16);
                n.r[10] = n.r[24] & 0xFFFFu64;
                n.r[1] = if (n.r[10] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80262E2C;
                } else {
                    cur_pc = 0x80262DFC;
                }
            }
            0x80262DFC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7D08)) as u64;
                n.r[11] = n.r[24] & 0xFFFFu64;
                let b_taken = n.r[11] == n.r[25];
                if b_taken {
                    cur_pc = 0x80262E2C;
                } else {
                    cur_pc = 0x80262E10;
                }
            }
            0x80262E10 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xA3u64;
                n.r[15] = n.r[24] & 0xFFFFu64;
                n.r[5] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80262E2Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262E2C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7BF4)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D08), n.r[8] as u16);
                cur_pc = 0x80262E3C;
            }
            0x80262E3C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x18C8)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262E74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262E4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262e4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262E4C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80262E74;
                } else {
                    cur_pc = 0x80262E60;
                }
            }
            0x80262E60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x3Cu64;
                n.r[31] = 0xFFFFFFFF80262E74u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80262E74 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x18C8)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80262E90;
                } else {
                    cur_pc = 0x80262E84;
                }
            }
            0x80262E84 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[10] as u8);
                cur_pc = 0x80262E90;
            }
            0x80262E90 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80262EE0;
                } else {
                    cur_pc = 0x80262EA0;
                }
            }
            0x80262EA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262EA8u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x80262EA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262EB0u64;
                n.cycles = cyc; n.pc = 0x802609F0; return;
            }
            0x80262EB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262EB8u64;
                n.r[4] = 0xA00Eu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80262EB8 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x4000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262EE0;
                }
            }
            0x80262EE0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262F0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80262EF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262ef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262EF0 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x4000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262F0C;
                }
            }
            0x80262F0C => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x41u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80262F30;
                } else {
                    cur_pc = 0x80262F20;
                }
            }
            0x80262F20 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262F94; return;
                } else {
                    cur_pc = 0x80262F28;
                }
            }
            0x80262F28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262F30;
                }
            }
            0x80262F30 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80262F4C;
                } else {
                    cur_pc = 0x80262F3C;
                }
            }
            0x80262F3C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FB4; return;
                } else {
                    cur_pc = 0x80262F44;
                }
            }
            0x80262F44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262F4C;
                }
            }
            0x80262F4C => {
                cyc += 4;
                n.r[15] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x1Fu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80262FBC; return;
                } else {
                    cur_pc = 0x80262F5C;
                }
            }
            0x80262F5C => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x6AF8)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262F74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262F7Cu64;
                n.cycles = cyc; n.pc = 0x802633E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262f7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262F7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262FBC;
                } else {
                    cur_pc = 0x80262F84;
                }
            }
            0x80262F84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262F8Cu64;
                n.cycles = cyc; n.pc = 0x8026303C; return;
            }
            0x80262F8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262FBC;
                } else {
                    cur_pc = 0x80262F94;
                }
            }
            0x80262F94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262F9Cu64;
                n.cycles = cyc; n.pc = 0x80263140; return;
            }
            0x80262F9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262FBC;
                } else {
                    cur_pc = 0x80262FA4;
                }
            }
            0x80262FA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262FACu64;
                n.cycles = cyc; n.pc = 0x80263358; return;
            }
            0x80262FAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80262FBC;
                } else {
                    cur_pc = 0x80262FB4;
                }
            }
            0x80262FB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80262FBCu64;
                n.cycles = cyc; n.pc = 0x80262FD0; return;
            }
            0x80262FBC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80262FD0 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80262FD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80262fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80262FD8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x1584)) as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80263004;
                } else {
                    cur_pc = 0x80262FF8;
                }
            }
            0x80262FF8 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[25] as u8);
                cur_pc = 0x80263004;
            }
            0x80263004 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x1584)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF934C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026302Cu64;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x8026302C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026303C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF8026304Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x8026304C => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1588)) as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263078; return;
                } else {
                    cur_pc = 0x8026306C;
                }
            }
            0x8026306C => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x80263078; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263078(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263078 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232C)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802630DC;
                } else {
                    cur_pc = 0x80263088;
                }
            }
            0x80263088 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[9] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[9];
                n.r[31] = 0xFFFFFFFF802630B0u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8027EED8; return;
            }
            0x802630B0 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026310C; return;
                } else {
                    cur_pc = 0x802630CC;
                }
            }
            0x802630CC => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026310C; return;
                } else {
                    cur_pc = 0x802630DC;
                }
            }
            0x802630DC => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026310C; return;
                } else {
                    cur_pc = 0x80263100;
                }
            }
            0x80263100 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x8026310C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026310c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026310C => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x146E)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x1588)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9354)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263130u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80263130 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80263140 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF80263158u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80263158 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x8026317C;
                } else {
                    cur_pc = 0x8026316C;
                }
            }
            0x8026316C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x802631A8;
                } else {
                    cur_pc = 0x80263174;
                }
            }
            0x80263174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802631F4; return;
                } else {
                    cur_pc = 0x8026317C;
                }
            }
            0x8026317C => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x146E)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1588)) as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802631F4; return;
                } else {
                    cur_pc = 0x80263198;
                }
            }
            0x80263198 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802631F4; return;
                } else {
                    cur_pc = 0x802631A8;
                }
            }
            0x802631A8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7806)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802631E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802631B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802631b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802631B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802631F4;
                } else {
                    cur_pc = 0x802631CC;
                }
            }
            0x802631CC => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x146E)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1588)) as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802631F4;
                } else {
                    cur_pc = 0x802631E8;
                }
            }
            0x802631E8 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[11] as u8);
                cur_pc = 0x802631F4;
            }
            0x802631F4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232C)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263258; return;
                } else {
                    cur_pc = 0x80263204;
                }
            }
            0x80263204 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x2E)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[13];
                n.r[31] = 0xFFFFFFFF8026322Cu64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8027EED8; return;
            }
            0x8026322C => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263288; return;
                } else {
                    cur_pc = 0x80263248;
                }
            }
            0x80263248 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263288; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263258; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263258(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263258 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80263288;
                } else {
                    cur_pc = 0x8026327C;
                }
            }
            0x8026327C => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[13] as u8);
                cur_pc = 0x80263288;
            }
            0x80263288 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x802632AC;
                } else {
                    cur_pc = 0x8026329C;
                }
            }
            0x8026329C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x802632D8;
                } else {
                    cur_pc = 0x802632A4;
                }
            }
            0x802632A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263344; return;
                } else {
                    cur_pc = 0x802632AC;
                }
            }
            0x802632AC => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x146E)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x1588)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF935C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802632D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802632D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263344; return;
                } else {
                    cur_pc = 0x802632D8;
                }
            }
            0x802632D8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263318; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802632EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802632ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802632EC => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x146E)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x1588)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9364)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263310u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80263310 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80263344;
                } else {
                    cur_pc = 0x80263318;
                }
            }
            0x80263318 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80263320u64;
                n.cycles = cyc; n.pc = 0x802C1B1C; return;
            }
            0x80263320 => {
                cyc += 9;
                n.r[17] = n.r[2] & 0xFFu64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x146E)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF936C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263344u64;
                n.r[6] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80263344 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80263358 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80263368u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80263368 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263394; return;
                } else {
                    cur_pc = 0x80263388;
                }
            }
            0x80263388 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x80263394; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263394 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802633B8;
                } else {
                    cur_pc = 0x802633B4;
                }
            }
            0x802633B4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x802633B8;
            }
            0x802633B8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9374)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802633D0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802633D0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802633E0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7B54)) as u64;
                cur_pc = 0x802633E8;
            }
            0x802633E8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263498; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802633F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802633f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802633F8 => {
                cyc += 17;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[25] as u32).wrapping_add(0xA)) as u64;
                n.r[7] = n.r16((n.r[25] as u32).wrapping_add(0xC)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[24] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[15];
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF8026343Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026394C; return;
            }
            0x8026343C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263894; return;
                } else {
                    cur_pc = 0x80263444;
                }
            }
            0x80263444 => {
                cyc += 21;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7B54), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BF8), 0u64 as u8);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x12)) as u64;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BF9), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7BBC), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFB), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BFC), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263894; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263498; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263498(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263498 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x8)) as u64;
                n.r[8] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 1) as i64 as u64;
                n.div(n.r[10] as i32, n.r[13] as i32);
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802634D0;
                } else {
                    cur_pc = 0x802634CC;
                }
            }
            0x802634CC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802634CC); return;
            }
            0x802634D0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802634E8;
                } else {
                    cur_pc = 0x802634DC;
                }
            }
            0x802634DC => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802634E8;
                } else {
                    cur_pc = 0x802634E4;
                }
            }
            0x802634E4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802634E4); return;
            }
            0x802634E8 => {
                cyc += 17;
                n.r[14] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFA), n.r[14] as u8);
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFA), n.r[24] as u8);
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as u64;
                n.r[11] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 1) as i64 as u64;
                n.div(n.r[12] as i32, n.r[14] as i32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80263530;
                } else {
                    cur_pc = 0x8026352C;
                }
            }
            0x8026352C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026352C); return;
            }
            0x80263530 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263548; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026353C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026353c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026353C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80263548;
                } else {
                    cur_pc = 0x80263544;
                }
            }
            0x80263544 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80263544); return;
            }
            0x80263548 => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[8] = n.r[24] & 0xFFu64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFA), n.r[11] as u8);
                n.r[31] = 0xFFFFFFFF80263574u64;
                n.r[4] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x80263574 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x7B54)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7B54)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7B56), n.r[2] as u16);
                let b_taken = (n.r[14] as i64) < 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802635E4; return;
                } else {
                    cur_pc = 0x802635A0;
                }
            }
            0x802635A0 => {
                cyc += 17;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7B54)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7B58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[11] as u32).wrapping_sub(0x2)) as u64;
                n.r[12] = n.r16(n.r[13] as u32) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_sub(0x2), n.r[14] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802635A0; return; }
                    cur_pc = 0x802635A0;
                } else {
                    n.cycles = cyc; n.pc = 0x802635E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802635e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802635E4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC28)) as u64;
                n.r[9] = n.r[10] & 0x2000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8026360C;
                } else {
                    cur_pc = 0x802635F8;
                }
            }
            0x802635F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7BFA)) as u64;
                n.r[31] = 0xFFFFFFFF8026360Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9380)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026360C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7BF8)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263804; return;
                } else {
                    cur_pc = 0x80263620;
                }
            }
            0x80263620 => {
                cyc += 17;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[12] as u32).wrapping_add(0xA)) as u64;
                n.r[7] = n.r16((n.r[12] as u32).wrapping_add(0xC)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[11] = n.r16((n.r[12] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[13];
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF80263664u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8026394C; return;
            }
            0x80263664 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263884; return;
                } else {
                    cur_pc = 0x8026366C;
                }
            }
            0x8026366C => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7B54)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7B56)) as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7BFC)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802636D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263698; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263698 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9390)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF802636ACu64;
                n.r[6] = n.r[10];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802636AC => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7B54)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7B56)) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFB), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BFC), n.r[25] as u16);
                cur_pc = 0x802636D4;
            }
            0x802636D4 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7B54)) as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80263708;
                } else {
                    cur_pc = 0x802636F8;
                }
            }
            0x802636F8 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802637E4; return;
                } else {
                    cur_pc = 0x80263708;
                }
            }
            0x80263708 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7B54)) as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7430)) as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[13] as u8);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026373C; return;
                } else {
                    cur_pc = 0x80263734;
                }
            }
            0x80263734 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026373Cu64;
                n.r[4] = 0x8008u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026373c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026373C => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80263768;
                } else {
                    cur_pc = 0x8026374C;
                }
            }
            0x8026374C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF93A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263760u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7D10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80263760 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80263780;
                } else {
                    cur_pc = 0x80263768;
                }
            }
            0x80263768 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF93B0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7D10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263780u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80263780 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7D10)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x3E0), n.r[11] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D28)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x3E4), n.r[24] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802637B4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8260; return;
            }
            0x802637B4 => {
                cyc += 12;
                n.r[16] = n.r[2];
                n.fpu_mtc1(4, n.r[16] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x6A78));
                n.fpu_w(33, 6, 4);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 6, 8);
                n.fpu_d(13, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF802637E4u64;
                n.cycles = cyc; n.pc = 0x802D82A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802637e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802637E4 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x7B54)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7B54), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BF8), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263884; return;
                } else {
                    cur_pc = 0x80263804;
                }
            }
            0x80263804 => {
                cyc += 10;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7BF8)) as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7BF9)) as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[11] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263884; return;
                } else {
                    cur_pc = 0x8026382C;
                }
            }
            0x8026382C => {
                cyc += 3;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[8] = n.r[24] & 0x3u64;
                if b_taken {
                    cur_pc = 0x80263844;
                } else {
                    cur_pc = 0x80263838;
                }
            }
            0x80263838 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80263844;
                } else {
                    cur_pc = 0x80263840;
                }
            }
            0x80263840 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                cur_pc = 0x80263844;
            }
            0x80263844 => {
                cyc += 6;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7BFA)) as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[10] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263884; return;
                } else {
                    cur_pc = 0x8026385C;
                }
            }
            0x8026385C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF93C0)) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[31] = 0xFFFFFFFF80263870u64;
                n.r[6] = n.r[15];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80263870 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7BF8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BF8), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x80263884; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263884 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7BFA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BF9), n.r[25] as u8);
                cur_pc = 0x80263894;
            }
            0x80263894 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7B54)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263938; return;
                } else {
                    cur_pc = 0x802638A8;
                }
            }
            0x802638A8 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[13] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263938; return;
                } else {
                    cur_pc = 0x802638BC;
                }
            }
            0x802638BC => {
                cyc += 17;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7B54)) as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[6] = n.r[12] ^ n.r[11];
                n.r[6] = if n.r[6] < 0x1u64 { 1 } else { 0 };
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80263900u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x7B58)) as u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            0x80263900 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x7B54)) as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263938; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263920; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263920 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[10] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802638BC; return;
                } else {
                    cur_pc = 0x80263938;
                }
            }
            0x80263938 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026394C => {
                cyc += 10;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[6] as i64) { 1 } else { 0 };
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802639A8;
                } else {
                    cur_pc = 0x80263974;
                }
            }
            0x80263974 => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (n.r[7] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802639A8;
                } else {
                    cur_pc = 0x80263980;
                }
            }
            0x80263980 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802639A8;
                } else {
                    cur_pc = 0x80263990;
                }
            }
            0x80263990 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802639A8;
                } else {
                    cur_pc = 0x802639A0;
                }
            }
            0x802639A0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802639A8 => {
                cyc += 3;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802639b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802639B4 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x200u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[25] & n.r[1];
                if b_taken {
                    cur_pc = 0x80263A00;
                } else {
                    cur_pc = 0x802639F8;
                }
            }
            0x802639F8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80263A20;
                } else {
                    cur_pc = 0x80263A00;
                }
            }
            0x80263A00 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x1Eu64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80263A20;
                } else {
                    cur_pc = 0x80263A14;
                }
            }
            0x80263A14 => {
                cyc += 3;
                n.r[10] = 0xFFu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x5A), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x80263A2C;
                } else {
                    cur_pc = 0x80263A20;
                }
            }
            0x80263A20 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x5A), n.r[11] as u16);
                cur_pc = 0x80263A2C;
            }
            0x80263A2C => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x41u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80263A50;
                } else {
                    cur_pc = 0x80263A40;
                }
            }
            0x80263A40 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263D4C; return;
                } else {
                    cur_pc = 0x80263A48;
                }
            }
            0x80263A48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    cur_pc = 0x80263A50;
                }
            }
            0x80263A50 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263A6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263A5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263a5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263A5C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E24; return;
                } else {
                    cur_pc = 0x80263A64;
                }
            }
            0x80263A64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    cur_pc = 0x80263A6C;
                }
            }
            0x80263A6C => {
                cyc += 4;
                n.r[12] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x1Fu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    cur_pc = 0x80263A7C;
                }
            }
            0x80263A7C => {
                cyc += 6;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[1] as u32).wrapping_sub(0x6A70)) as i32 as i64 as u64;
                let j_tgt = n.r[12] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80263A94 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x440u64;
                if b_taken {
                    cur_pc = 0x80263ABC;
                } else {
                    cur_pc = 0x80263AB4;
                }
            }
            0x80263AB4 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80263AC4;
                } else {
                    cur_pc = 0x80263ABC;
                }
            }
            0x80263ABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80263AC8;
                } else {
                    cur_pc = 0x80263AC4;
                }
            }
            0x80263AC4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80263AC8;
            }
            0x80263AC8 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x7B54)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    cur_pc = 0x80263AE4;
                }
            }
            0x80263AE4 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263AFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263afc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263AFC => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7BFB)) as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263BA8; return;
                } else {
                    cur_pc = 0x80263B14;
                }
            }
            0x80263B14 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7B54)) as u64;
                let b_taken = n.r[14] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263BA8; return;
                } else {
                    cur_pc = 0x80263B24;
                }
            }
            0x80263B24 => {
                cyc += 31;
                n.r[25] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x12)) as i32 as i64 as u64;
                n.r[9] = 0x18u64;
                n.r[11] = 0x14u64;
                n.r[15] = 0x14u64;
                n.r[14] = 0x1u64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[31] = 0xFFFFFFFF80263BA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263BA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263CD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263BA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263ba8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263BA8 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7B54)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263C4C; return;
                } else {
                    cur_pc = 0x80263BC0;
                }
            }
            0x80263BC0 => {
                cyc += 33;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x18u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x12)) as i32 as i64 as u64;
                n.r[13] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.r[24] = 0x14u64;
                n.r[25] = 0x14u64;
                n.r[9] = 0x1u64;
                n.r[12] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80263C44u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263C44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263CD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263C4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263c4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263C4C => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x18u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x12)) as i32 as i64 as u64;
                n.r[14] = 0xA0u64;
                n.r[15] = 0xA0u64;
                n.r[12] = 0x14u64;
                n.r[10] = 0x14u64;
                n.r[13] = 0x1u64;
                n.r[11] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                cur_pc = 0x80263CCC;
            }
            0x80263CCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80263CD4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263cd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263CD4 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[13] & 0x440u64;
                if b_taken {
                    cur_pc = 0x80263D04;
                } else {
                    cur_pc = 0x80263CFC;
                }
            }
            0x80263CFC => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80263D0C;
                } else {
                    cur_pc = 0x80263D04;
                }
            }
            0x80263D04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80263D10;
                } else {
                    cur_pc = 0x80263D0C;
                }
            }
            0x80263D0C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80263D10;
            }
            0x80263D10 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7B54)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    cur_pc = 0x80263D2C;
                }
            }
            0x80263D2C => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263AFC; return;
                } else {
                    cur_pc = 0x80263D44;
                }
            }
            0x80263D44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263D4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263d4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263D4C => {
                cyc += 25;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x38u64;
                n.r[12] = 0x14u64;
                n.r[13] = 0x14u64;
                n.r[10] = 0x14u64;
                n.r[11] = 0x1u64;
                n.r[15] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80263DB0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263DB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263DB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263db8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263DB8 => {
                cyc += 25;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x1Cu64;
                n.r[25] = 0x12u64;
                n.r[12] = 0x14u64;
                n.r[13] = 0x14u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80263E1Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263E1C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263E88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263E24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263E24 => {
                cyc += 25;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x38u64;
                n.r[8] = 0x12u64;
                n.r[25] = 0x14u64;
                n.r[12] = 0x14u64;
                n.r[13] = 0x1u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7B60)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80263E88u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263E88 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[24] = 0xFFu64;
                n.r[1] = n.r[1] | 0x104u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5E), n.r[24] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5F), 0u64 as u8);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[9] & n.r[1];
                if b_taken {
                    cur_pc = 0x80263EC0;
                } else {
                    cur_pc = 0x80263EB8;
                }
            }
            0x80263EB8 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263EE4; return;
                } else {
                    cur_pc = 0x80263EC0;
                }
            }
            0x80263EC0 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7BF4)) as u64;
                n.r[10] = if (n.r[25] as i64) < (10i64) { 1 } else { 0 };
                n.r[11] = n.r[10] & 0xFFu64;
                let b_taken = n.r[11] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5D), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263EF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263ED8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263ed8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263ED8 => {
                cyc += 3;
                n.r[15] = 0xFFu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5F), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80263EF4;
                } else {
                    cur_pc = 0x80263EE4;
                }
            }
            0x80263EE4 => {
                cyc += 5;
                n.r[14] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x5D), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5F), n.r[14] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5E), 0u64 as u8);
                cur_pc = 0x80263EF4;
            }
            0x80263EF4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7BF4)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80263F08;
                } else {
                    cur_pc = 0x80263F04;
                }
            }
            0x80263F04 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x5D), 0u64 as u8);
                cur_pc = 0x80263F08;
            }
            0x80263F08 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x5D)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80263F34;
                } else {
                    cur_pc = 0x80263F14;
                }
            }
            0x80263F14 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.divu(n.r[9] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[1] = if n.r[12] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026402C; return;
                } else {
                    cur_pc = 0x80263F34;
                }
            }
            0x80263F34 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80263FC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263F48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263f48(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263F48 => {
                cyc += 29;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5E)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x18u64;
                n.r[14] = 0x10u64;
                n.r[24] = 0x10u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7BB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF80263FBCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x80263FBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026402C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80263FC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80263fc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80263FC4 => {
                cyc += 26;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7BD8)) as i16 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x5E)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x1Cu64;
                n.r[15] = 0x10u64;
                n.r[14] = 0x10u64;
                n.r[24] = 0x1u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x2A)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7BB0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF8026402Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

