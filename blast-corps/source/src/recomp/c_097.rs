// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802A8FB4 {
            if v_pc < 0x802A87FC {
                if v_pc < 0x802A8394 {
                    if v_pc < 0x802A8144 {
                        if v_pc >= 0x802A801C && v_pc <= 0x802A8064 { f_802a801c(n); }
                        else                         if v_pc >= 0x802A8070 && v_pc <= 0x802A80DC { f_802a8070(n); }
                        else                         if v_pc >= 0x802A80E4 && v_pc <= 0x802A813C { f_802a80e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A8144 && v_pc <= 0x802A8168 { f_802a8144(n); }
                        else                         if v_pc >= 0x802A81E8 && v_pc <= 0x802A8258 { f_802a81e8(n); }
                        else                         if v_pc >= 0x802A826C && v_pc <= 0x802A82FC { f_802a826c(n); }
                        else                         if v_pc >= 0x802A8300 && v_pc <= 0x802A8390 { f_802a8300(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A85C8 {
                        if v_pc >= 0x802A8394 && v_pc <= 0x802A8428 { f_802a8394(n); }
                        else                         if v_pc >= 0x802A843C && v_pc <= 0x802A84B0 { f_802a843c(n); }
                        else                         if v_pc >= 0x802A84C0 && v_pc <= 0x802A8540 { f_802a84c0(n); }
                        else                         if v_pc >= 0x802A8548 && v_pc <= 0x802A85C4 { f_802a8548(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A85C8 && v_pc <= 0x802A863C { f_802a85c8(n); }
                        else                         if v_pc >= 0x802A8648 && v_pc <= 0x802A86D4 { f_802a8648(n); }
                        else                         if v_pc >= 0x802A86EC && v_pc <= 0x802A8768 { f_802a86ec(n); }
                        else                         if v_pc >= 0x802A8778 && v_pc <= 0x802A87F4 { f_802a8778(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A8BC8 {
                    if v_pc < 0x802A89A8 {
                        if v_pc >= 0x802A87FC && v_pc <= 0x802A8828 { f_802a87fc(n); }
                        else                         if v_pc >= 0x802A8838 && v_pc <= 0x802A88D4 { f_802a8838(n); }
                        else                         if v_pc >= 0x802A88D8 && v_pc <= 0x802A8938 { f_802a88d8(n); }
                        else                         if v_pc >= 0x802A8944 && v_pc <= 0x802A89A4 { f_802a8944(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A89A8 && v_pc <= 0x802A8A04 { f_802a89a8(n); }
                        else                         if v_pc >= 0x802A8A14 && v_pc <= 0x802A8A9C { f_802a8a14(n); }
                        else                         if v_pc >= 0x802A8AB8 && v_pc <= 0x802A8B10 { f_802a8ab8(n); }
                        else                         if v_pc >= 0x802A8B64 && v_pc <= 0x802A8BB8 { f_802a8b64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A8DB4 {
                        if v_pc >= 0x802A8BC8 && v_pc <= 0x802A8C18 { f_802a8bc8(n); }
                        else                         if v_pc >= 0x802A8C24 && v_pc <= 0x802A8C74 { f_802a8c24(n); }
                        else                         if v_pc >= 0x802A8C7C && v_pc <= 0x802A8D18 { f_802a8c7c(n); }
                        else                         if v_pc >= 0x802A8D24 && v_pc <= 0x802A8DA0 { f_802a8d24(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A8DB4 && v_pc <= 0x802A8DDC { f_802a8db4(n); }
                        else                         if v_pc >= 0x802A8E34 && v_pc <= 0x802A8EB4 { f_802a8e34(n); }
                        else                         if v_pc >= 0x802A8EBC && v_pc <= 0x802A8EFC { f_802a8ebc(n); }
                        else                         if v_pc >= 0x802A8F10 && v_pc <= 0x802A8F94 { f_802a8f10(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802A97B0 {
                if v_pc < 0x802A9368 {
                    if v_pc < 0x802A9184 {
                        if v_pc >= 0x802A8FB4 && v_pc <= 0x802A9028 { f_802a8fb4(n); }
                        else                         if v_pc >= 0x802A9038 && v_pc <= 0x802A90B8 { f_802a9038(n); }
                        else                         if v_pc >= 0x802A90E4 && v_pc <= 0x802A9164 { f_802a90e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A9184 && v_pc <= 0x802A91F0 { f_802a9184(n); }
                        else                         if v_pc >= 0x802A9200 && v_pc <= 0x802A9270 { f_802a9200(n); }
                        else                         if v_pc >= 0x802A9278 && v_pc <= 0x802A92FC { f_802a9278(n); }
                        else                         if v_pc >= 0x802A9304 && v_pc <= 0x802A9364 { f_802a9304(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A95A4 {
                        if v_pc >= 0x802A9368 && v_pc <= 0x802A93E0 { f_802a9368(n); }
                        else                         if v_pc >= 0x802A9408 && v_pc <= 0x802A9460 { f_802a9408(n); }
                        else                         if v_pc >= 0x802A94A4 && v_pc <= 0x802A9530 { f_802a94a4(n); }
                        else                         if v_pc >= 0x802A9540 && v_pc <= 0x802A9558 { f_802a9540(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A95A4 && v_pc <= 0x802A9624 { f_802a95a4(n); }
                        else                         if v_pc >= 0x802A9648 && v_pc <= 0x802A96D0 { f_802a9648(n); }
                        else                         if v_pc >= 0x802A96D8 && v_pc <= 0x802A96D8 { f_802a96d8(n); }
                        else                         if v_pc >= 0x802A9710 && v_pc <= 0x802A97A0 { f_802a9710(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A9C0C {
                    if v_pc < 0x802A9A10 {
                        if v_pc >= 0x802A97B0 && v_pc <= 0x802A9830 { f_802a97b0(n); }
                        else                         if v_pc >= 0x802A984C && v_pc <= 0x802A98F0 { f_802a984c(n); }
                        else                         if v_pc >= 0x802A98F4 && v_pc <= 0x802A9968 { f_802a98f4(n); }
                        else                         if v_pc >= 0x802A996C && v_pc <= 0x802A9A04 { f_802a996c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A9A10 && v_pc <= 0x802A9A88 { f_802a9a10(n); }
                        else                         if v_pc >= 0x802A9AB4 && v_pc <= 0x802A9B58 { f_802a9ab4(n); }
                        else                         if v_pc >= 0x802A9B64 && v_pc <= 0x802A9BB8 { f_802a9b64(n); }
                        else                         if v_pc >= 0x802A9BC0 && v_pc <= 0x802A9C04 { f_802a9bc0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A9E4C {
                        if v_pc >= 0x802A9C0C && v_pc <= 0x802A9C60 { f_802a9c0c(n); }
                        else                         if v_pc >= 0x802A9CAC && v_pc <= 0x802A9D2C { f_802a9cac(n); }
                        else                         if v_pc >= 0x802A9D44 && v_pc <= 0x802A9DA0 { f_802a9d44(n); }
                        else                         if v_pc >= 0x802A9DC0 && v_pc <= 0x802A9E44 { f_802a9dc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A9E4C && v_pc <= 0x802A9EB4 { f_802a9e4c(n); }
                        else                         if v_pc >= 0x802A9EC4 && v_pc <= 0x802A9EC4 { f_802a9ec4(n); }
                        else                         if v_pc >= 0x802A9F24 && v_pc <= 0x802A9FB0 { f_802a9f24(n); }
                        else                         if v_pc >= 0x802A9FBC && v_pc <= 0x802A9FF8 { f_802a9fbc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802A801C || nxt > 0x802A9FF8 { return; }
    }
}

pub fn f_802a801c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A801C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A801C); return;
            }
            0x802A8020 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A8038;
                } else {
                    cur_pc = 0x802A802C;
                }
            }
            0x802A802C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8038;
                } else {
                    cur_pc = 0x802A8034;
                }
            }
            0x802A8034 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8034); return;
            }
            0x802A8038 => {
                cyc += 5;
                n.r[13] = n.lo;
                n.r[13] = n.lo;
                cur_pc = 0x802A8048;
            }
            0x802A8048 => {
                cyc += 3;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8058;
                } else {
                    cur_pc = 0x802A8054;
                }
            }
            0x802A8054 => {
                cyc += 2;
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8058;
            }
            0x802A8058 => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8064;
                } else {
                    cur_pc = 0x802A8060;
                }
            }
            0x802A8060 => {
                cyc += 2;
                n.r[12] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8064;
            }
            0x802A8064 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A80C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8070; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8070(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8070 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A809C;
                } else {
                    cur_pc = 0x802A8078;
                }
            }
            0x802A8078 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8110; return;
                } else {
                    cur_pc = 0x802A8084;
                }
            }
            0x802A8084 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A810C; return;
                } else {
                    cur_pc = 0x802A8094;
                }
            }
            0x802A8094 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8110; return;
                } else {
                    cur_pc = 0x802A809C;
                }
            }
            0x802A809C => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8110; return;
                } else {
                    cur_pc = 0x802A80AC;
                }
            }
            0x802A80AC => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF000)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A810C; return;
                } else {
                    cur_pc = 0x802A80BC;
                }
            }
            0x802A80BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8110; return;
                } else {
                    cur_pc = 0x802A80C4;
                }
            }
            0x802A80C4 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A80EC; return;
                } else {
                    cur_pc = 0x802A80D0;
                }
            }
            0x802A80D0 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) < 0;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A810C; return;
                } else {
                    cur_pc = 0x802A80DC;
                }
            }
            0x802A80DC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A810C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A80E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a80e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A80E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A8110;
                } else {
                    cur_pc = 0x802A80EC;
                }
            }
            0x802A80EC => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A810C;
                } else {
                    cur_pc = 0x802A80FC;
                }
            }
            0x802A80FC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A810C;
                } else {
                    cur_pc = 0x802A8104;
                }
            }
            0x802A8104 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A8110;
                } else {
                    cur_pc = 0x802A810C;
                }
            }
            0x802A810C => {
                cyc += 2;
                n.r[10] = n.r[11];
                cur_pc = 0x802A8110;
            }
            0x802A8110 => {
                cyc += 4;
                n.w16(n.r[9] as u32, n.r[10] as u16);
                n.r[13] = n.r8(n.r[22] as u32) as i8 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8160; return;
                } else {
                    cur_pc = 0x802A8120;
                }
            }
            0x802A8120 => {
                cyc += 3;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8130;
                } else {
                    cur_pc = 0x802A812C;
                }
            }
            0x802A812C => {
                cyc += 2;
                n.r[12] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8130;
            }
            0x802A8130 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8144; return;
                } else {
                    cur_pc = 0x802A813C;
                }
            }
            0x802A813C => {
                cyc += 3;
                n.r[13] = 0x1000u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A8144; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8144 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (342i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8158;
                } else {
                    cur_pc = 0x802A8150;
                }
            }
            0x802A8150 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[21] as u32, n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8300; return;
                } else {
                    cur_pc = 0x802A8158;
                }
            }
            0x802A8158 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                n.w8(n.r[22] as u32, n.r[15] as u8);
                cur_pc = 0x802A8160;
            }
            0x802A8160 => {
                cyc += 2;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A82F4; return;
                } else {
                    cur_pc = 0x802A8168;
                }
            }
            0x802A8168 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x2C08)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (7i64) { 1 } else { 0 };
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.cycles = cyc; n.pc = 0x802A81E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a81e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A81E8 => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                let b_taken = n.r[1] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A826C; return;
                } else {
                    cur_pc = 0x802A81FC;
                }
            }
            0x802A81FC => {
                cyc += 12;
                n.r[20] = n.r[14];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C08), 0u64 as u8);
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2770));
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[21] = 0u64;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8230;
                } else {
                    cur_pc = 0x802A822C;
                }
            }
            0x802A822C => {
                cyc += 2;
                n.r[20] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8230;
            }
            0x802A8230 => {
                cyc += 10;
                n.fpu_mtc1(0, n.r[20] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xAu64;
                n.fpu_w(32, 0, 0);
                n.r[6] = 0x0u64;
                n.fpu_s(2, 4, 0, 2);
                n.fpu_s(0, 6, 6, 4);
                n.r[20] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF802A8258u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2C04), n.r[20] as u32);
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802A8258 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r[2];
                n.r[5] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802A826Cu64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x2C04)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a826c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A826C => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C08), n.r[21] as u8);
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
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
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                cur_pc = 0x802A82EC;
            }
            0x802A82EC => {
                cyc += 3;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802A82F4;
            }
            0x802A82F4 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[11];
                n.w16(n.r[21] as u32, n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8300; return;
                } else {
                    cur_pc = 0x802A82FC;
                }
            }
            0x802A82FC => {
                cyc += 2;
                n.w8(n.r[22] as u32, 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A8300; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8300(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8300 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8314 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x740C)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[4] = ((n.r[2] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                let b_taken = n.r[1] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8394; return;
                } else {
                    cur_pc = 0x802A8350;
                }
            }
            0x802A8350 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF802F0000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x5C58)) as i32 as i64 as u64;
                cur_pc = 0x802A8360;
            }
            0x802A8360 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8394; return;
                } else {
                    cur_pc = 0x802A836C;
                }
            }
            0x802A836C => {
                cyc += 3;
                n.r[5] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] != n.r[6];
                if b_taken {
                    n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A8360; return; }
                    cur_pc = 0x802A8360;
                } else {
                    cur_pc = 0x802A8378;
                }
            }
            0x802A8378 => {
                cyc += 6;
                n.r[5] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A8360; return; }
                    cur_pc = 0x802A8360;
                } else {
                    cur_pc = 0x802A8390;
                }
            }
            0x802A8390 => {
                cyc += 2;
                n.r[13] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A8394; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8394 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A83B8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[23]);
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A8424;
                } else {
                    cur_pc = 0x802A83D4;
                }
            }
            0x802A83D4 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A8424;
                } else {
                    cur_pc = 0x802A83E4;
                }
            }
            0x802A83E4 => {
                cyc += 4;
                n.r[9] = n.r8(n.r[16] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A8424;
                } else {
                    cur_pc = 0x802A83F4;
                }
            }
            0x802A83F4 => {
                cyc += 5;
                n.r[11] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[8] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A8424;
                } else {
                    cur_pc = 0x802A8408;
                }
            }
            0x802A8408 => {
                cyc += 7;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.fpu_mtc1(12, n.r[8] as u32);
                n.fpu_w(32, 10, 10);
                n.fpu_w(32, 12, 12);
                n.fpu_s(3, 12, 12, 10);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(12, n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802A8428;
                } else {
                    cur_pc = 0x802A8424;
                }
            }
            0x802A8424 => {
                cyc += 2;
                n.fpu_lwc1(12, n.r[24] as u32);
                cur_pc = 0x802A8428;
            }
            0x802A8428 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a843c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A843C => {
                cyc += 3;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC22)) as u64;
                cur_pc = 0x802A8444;
            }
            0x802A8444 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8460;
                } else {
                    cur_pc = 0x802A8454;
                }
            }
            0x802A8454 => {
                cyc += 3;
                n.r[9] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8580; return;
                } else {
                    cur_pc = 0x802A8460;
                }
            }
            0x802A8460 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802A84B0;
                } else {
                    cur_pc = 0x802A8468;
                }
            }
            0x802A8468 => {
                cyc += 3;
                n.r[9] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A8494;
                } else {
                    cur_pc = 0x802A8474;
                }
            }
            0x802A8474 => {
                cyc += 6;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x92)) as i16 as i64 as u64;
                n.r[24] = ((n.r[10] as i32) >> 1) as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A84B0;
                } else {
                    cur_pc = 0x802A848C;
                }
            }
            0x802A848C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x802A84B0;
                } else {
                    cur_pc = 0x802A8494;
                }
            }
            0x802A8494 => {
                cyc += 6;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[24] = ((n.r[10] as i32) >> 1) as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A84B0;
                } else {
                    cur_pc = 0x802A84AC;
                }
            }
            0x802A84AC => {
                cyc += 2;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                cur_pc = 0x802A84B0;
            }
            0x802A84B0 => {
                cyc += 4;
                n.r[9] = n.r8(n.r[16] as u32) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8580; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A84C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a84c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A84C0 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8580; return;
                } else {
                    cur_pc = 0x802A84D0;
                }
            }
            0x802A84D0 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8580; return;
                } else {
                    cur_pc = 0x802A84E0;
                }
            }
            0x802A84E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A84E8u64;
                n.cycles = cyc; n.pc = 0x802A8590; return;
            }
            0x802A84E8 => {
                cyc += 12;
                n.fpu_mtc1(0, n.r[9] as u32);
                n.r[1] = 0xFFFFFFFFC0800000u64;
                n.r[9] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[10] = n.fpu_mfc1(0);
                let b_taken = n.r[15] == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A853C;
                } else {
                    cur_pc = 0x802A8518;
                }
            }
            0x802A8518 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    cur_pc = 0x802A853C;
                } else {
                    cur_pc = 0x802A8524;
                }
            }
            0x802A8524 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    cur_pc = 0x802A853C;
                } else {
                    cur_pc = 0x802A852C;
                }
            }
            0x802A852C => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A853C;
                } else {
                    cur_pc = 0x802A8534;
                }
            }
            0x802A8534 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802A8540;
                } else {
                    cur_pc = 0x802A853C;
                }
            }
            0x802A853C => {
                cyc += 2;
                n.r[10] = 0x3u64;
                cur_pc = 0x802A8540;
            }
            0x802A8540 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A857C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8548; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8548 => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A8564;
                } else {
                    cur_pc = 0x802A8550;
                }
            }
            0x802A8550 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A8578;
                } else {
                    cur_pc = 0x802A855C;
                }
            }
            0x802A855C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A857C;
                } else {
                    cur_pc = 0x802A8564;
                }
            }
            0x802A8564 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A8578;
                } else {
                    cur_pc = 0x802A8570;
                }
            }
            0x802A8570 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A857C;
                } else {
                    cur_pc = 0x802A8578;
                }
            }
            0x802A8578 => {
                cyc += 2;
                n.r[9] = 0x0u64;
                cur_pc = 0x802A857C;
            }
            0x802A857C => {
                cyc += 2;
                n.w16(n.r[14] as u32, n.r[9] as u16);
                cur_pc = 0x802A8580;
            }
            0x802A8580 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8590 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.r[9] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[12] = (n.r[11] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A85C8; return;
                } else {
                    cur_pc = 0x802A85C4;
                }
            }
            0x802A85C4 => {
                cyc += 2;
                n.r[12] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A85C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a85c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A85C8 => {
                cyc += 3;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[14] = (n.r[13] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A85D8;
                } else {
                    cur_pc = 0x802A85D4;
                }
            }
            0x802A85D4 => {
                cyc += 2;
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A85D8;
            }
            0x802A85D8 => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A85EC;
                } else {
                    cur_pc = 0x802A85E4;
                }
            }
            0x802A85E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[13];
                if b_taken {
                    cur_pc = 0x802A85F0;
                } else {
                    cur_pc = 0x802A85EC;
                }
            }
            0x802A85EC => {
                cyc += 2;
                n.r[9] = n.r[11];
                cur_pc = 0x802A85F0;
            }
            0x802A85F0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A860C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[22]);
                n.r[1] = 0x40000000u64;
                n.r[8] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(14, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                let b_taken = n.r[8] == 0u64;
                n.fpu_s(5, 10, 12, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8690; return;
                } else {
                    cur_pc = 0x802A863C;
                }
            }
            0x802A863C => {
                cyc += 3;
                n.fpu_s(61, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8648; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8648(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8648 => {
                cyc += 10;
                n.fpu_s(3, 18, 10, 14);
                n.fpu_mtc1(14, n.r[8] as u32);
                n.fpu_w(32, 14, 14);
                n.fpu_s(1, 16, 16, 18);
                n.fpu_s(2, 16, 16, 14);
                n.fpu_s(12, 16, 16, 0);
                n.r[8] = n.fpu_mfc1(16);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A8690;
                } else {
                    cur_pc = 0x802A8670;
                }
            }
            0x802A8670 => {
                cyc += 9;
                n.fpu_s(2, 16, 10, 14);
                n.fpu_mtc1(14, n.r[8] as u32);
                n.fpu_w(32, 14, 14);
                n.fpu_s(3, 16, 14, 16);
                n.fpu_s(12, 16, 16, 0);
                n.r[8] = n.fpu_mfc1(16);
                cur_pc = 0x802A8690;
            }
            0x802A8690 => {
                cyc += 5;
                n.r[13] = n.r[12];
                n.r[2] = 0x400u64;
                n.div(n.r[13] as i32, n.r[2] as i32);
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A86A8;
                } else {
                    cur_pc = 0x802A86A4;
                }
            }
            0x802A86A4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A86A4); return;
            }
            0x802A86A8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A86C0;
                } else {
                    cur_pc = 0x802A86B4;
                }
            }
            0x802A86B4 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A86C0;
                } else {
                    cur_pc = 0x802A86BC;
                }
            }
            0x802A86BC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A86BC); return;
            }
            0x802A86C0 => {
                cyc += 5;
                n.r[13] = n.lo;
                n.r[13] = n.hi;
                n.r[3] = n.r[13];
                n.r[31] = 0xFFFFFFFF802A86D4u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802A86D4 => {
                cyc += 6;
                n.mult(n.r[8] as i32, n.r[30] as i32);
                n.r[3] = n.r[13];
                n.r[21] = n.lo;
                n.r[21] = ((n.r[21] as i32) >> 16) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A86ECu64;
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a86ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A86EC => {
                cyc += 8;
                n.mult(n.r[8] as i32, n.r[30] as i32);
                n.r[1] = if (n.r[12] as i64) < (1024i64) { 1 } else { 0 };
                n.r[19] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[22] = n.lo;
                n.r[22] = ((n.r[22] as i32) >> 16) as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8718;
                } else {
                    cur_pc = 0x802A870C;
                }
            }
            0x802A870C => {
                cyc += 3;
                n.r[8] = ((n.r[19] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[20] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A8750;
                } else {
                    cur_pc = 0x802A8718;
                }
            }
            0x802A8718 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8730;
                } else {
                    cur_pc = 0x802A8724;
                }
            }
            0x802A8724 => {
                cyc += 3;
                n.r[8] = ((n.r[19] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[20] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A8750;
                } else {
                    cur_pc = 0x802A8730;
                }
            }
            0x802A8730 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (3072i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8748;
                } else {
                    cur_pc = 0x802A873C;
                }
            }
            0x802A873C => {
                cyc += 3;
                n.r[8] = ((n.r[19] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[20] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A8750;
                } else {
                    cur_pc = 0x802A8748;
                }
            }
            0x802A8748 => {
                cyc += 3;
                n.r[8] = ((n.r[19] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[20] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8750;
            }
            0x802A8750 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8768 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A8778u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[12]);
                n.cycles = cyc; n.pc = 0x802A8CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8778(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8778 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2BFE), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2BFC), n.r[30] as u16);
                n.r[2] = n.r16(n.r[20] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2BFA), n.r[2] as u16);
                n.r[2] = n.r8(n.r[16] as u32) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF2), n.r[2] as u8);
                n.r[31] = 0xFFFFFFFF802A87A8u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9B), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A90E4; return;
            }
            0x802A87A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A87B0u64;
                n.cycles = cyc; n.pc = 0x802A8FF4; return;
            }
            0x802A87B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A87B8u64;
                n.cycles = cyc; n.pc = 0x802A8FB4; return;
            }
            0x802A87B8 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802A87BC;
            }
            0x802A87BC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x2BF0)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802A87E4;
                } else {
                    cur_pc = 0x802A87CC;
                }
            }
            0x802A87CC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A87E4;
                } else {
                    cur_pc = 0x802A87D4;
                }
            }
            0x802A87D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A87DCu64;
                n.cycles = cyc; n.pc = 0x802A9038; return;
            }
            0x802A87DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8838; return;
                } else {
                    cur_pc = 0x802A87E4;
                }
            }
            0x802A87E4 => {
                cyc += 4;
                n.r[4] = ((n.r[16] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8800; return;
                } else {
                    cur_pc = 0x802A87F4;
                }
            }
            0x802A87F4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8820; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A87FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a87fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A87FC => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802A87FC); return;
            }
            0x802A8800 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A8808u64;
                n.cycles = cyc; n.pc = 0x802A93B0; return;
            }
            0x802A8808 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A87BC; return;
                } else {
                    cur_pc = 0x802A8818;
                }
            }
            0x802A8818 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8838; return;
                } else {
                    cur_pc = 0x802A8820;
                }
            }
            0x802A8820 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A8828u64;
                n.cycles = cyc; n.pc = 0x802A95A4; return;
            }
            0x802A8828 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A87BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8838; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8838 => {
                cyc += 33;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD3EE)) as i32 as i64 as u64;
                n.r[7] = n.r8(n.r[5] as u32) as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD398)) as i32 as i64 as u64;
                n.w8(n.r[16] as u32, n.r[7] as u8);
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x1)) as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x1), n.r[7] as u8);
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x2)) as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x2), n.r[7] as u8);
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[10] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.w32(n.r[23] as u32, n.r[5] as u32);
                n.r[21] = ((n.r[6] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0xC), n.r[6] as u32);
                n.w32((n.r[23] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.r[10] = n.r32((n.r[23] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x18), n.r[7] as u32);
                n.w32((n.r[23] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[8] = ((n.r[6] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w32(n.r[17] as u32, n.r[9] as u32);
                cur_pc = 0x802A88B8;
            }
            0x802A88B8 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32) >> 1) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) < 0;
                n.w32(n.r[18] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8918; return;
                } else {
                    cur_pc = 0x802A88C4;
                }
            }
            0x802A88C4 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[30] as i32);
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A88D8; return;
                } else {
                    cur_pc = 0x802A88D4;
                }
            }
            0x802A88D4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A88D4); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a88d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A88D8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[30] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A88F0;
                } else {
                    cur_pc = 0x802A88E4;
                }
            }
            0x802A88E4 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A88F0;
                } else {
                    cur_pc = 0x802A88EC;
                }
            }
            0x802A88EC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A88EC); return;
            }
            0x802A88F0 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8900u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8900 => {
                cyc += 6;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[30] = (0u32.wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), n.r[30] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8970; return;
                } else {
                    cur_pc = 0x802A8918;
                }
            }
            0x802A8918 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8924;
                } else {
                    cur_pc = 0x802A8920;
                }
            }
            0x802A8920 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8924;
            }
            0x802A8924 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[30] as i32);
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8938;
                } else {
                    cur_pc = 0x802A8934;
                }
            }
            0x802A8934 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8934); return;
            }
            0x802A8938 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[30] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8950; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8944; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8944(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8944 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8950;
                } else {
                    cur_pc = 0x802A894C;
                }
            }
            0x802A894C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A894C); return;
            }
            0x802A8950 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8960u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8960 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), n.r[30] as u16);
                cur_pc = 0x802A8970;
            }
            0x802A8970 => {
                cyc += 3;
                n.r[21] = ((n.r[7] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A89CC; return;
                } else {
                    cur_pc = 0x802A897C;
                }
            }
            0x802A897C => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[25] as i32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8990;
                } else {
                    cur_pc = 0x802A898C;
                }
            }
            0x802A898C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A898C); return;
            }
            0x802A8990 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A89A8; return;
                } else {
                    cur_pc = 0x802A899C;
                }
            }
            0x802A899C => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A89A8; return;
                } else {
                    cur_pc = 0x802A89A4;
                }
            }
            0x802A89A4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A89A4); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a89a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A89A8 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A89B8u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A89B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[8] as u32, n.r[30] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8A28; return;
                } else {
                    cur_pc = 0x802A89CC;
                }
            }
            0x802A89CC => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A89D8;
                } else {
                    cur_pc = 0x802A89D4;
                }
            }
            0x802A89D4 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A89D8;
            }
            0x802A89D8 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[25] as i32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802A89EC;
                } else {
                    cur_pc = 0x802A89E8;
                }
            }
            0x802A89E8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A89E8); return;
            }
            0x802A89EC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A8A04;
                } else {
                    cur_pc = 0x802A89F8;
                }
            }
            0x802A89F8 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8A04;
                } else {
                    cur_pc = 0x802A8A00;
                }
            }
            0x802A8A00 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8A00); return;
            }
            0x802A8A04 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8A14u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8a14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8A14 => {
                cyc += 6;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[30] = (0u32.wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[30] as u16);
                cur_pc = 0x802A8A28;
            }
            0x802A8A28 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[28]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD3A8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD398)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) >> 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) >> 1) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A8A78u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802A8B10; return;
            }
            0x802A8A78 => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[5] as u32);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x2BFA)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[7] as u32);
                n.r[4] = n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[5] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A8A9Cu64;
                n.r[7] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802582C4; return;
            }
            0x802A8A9C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF802A8AB8u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9164; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8ab8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8AB8 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD3F5)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[5] as u32) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFu64;
                if b_taken {
                    cur_pc = 0x802A8AFC;
                } else {
                    cur_pc = 0x802A8ACC;
                }
            }
            0x802A8ACC => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A8AFC;
                } else {
                    cur_pc = 0x802A8AD4;
                }
            }
            0x802A8AD4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x2BF1)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802A8AFC;
                } else {
                    cur_pc = 0x802A8AE4;
                }
            }
            0x802A8AE4 => {
                cyc += 6;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A8AFCu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A92C8; return;
            }
            0x802A8AFC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8B10 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[30]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3A8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[30] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[6] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2BFE)) as i16 as i64 as u64;
                n.r[30] = n.r16((n.r[30] as u32).wrapping_sub(0x2BFC)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) < 0;
                n.r[7] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8BAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8B64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8B64 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[30] as i32);
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8B78;
                } else {
                    cur_pc = 0x802A8B74;
                }
            }
            0x802A8B74 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8B74); return;
            }
            0x802A8B78 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[30] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A8B90;
                } else {
                    cur_pc = 0x802A8B84;
                }
            }
            0x802A8B84 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8B90;
                } else {
                    cur_pc = 0x802A8B8C;
                }
            }
            0x802A8B8C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8B8C); return;
            }
            0x802A8B90 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8BA0u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8BA0 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = (0u32.wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8BF8; return;
                } else {
                    cur_pc = 0x802A8BAC;
                }
            }
            0x802A8BAC => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8BB8;
                } else {
                    cur_pc = 0x802A8BB4;
                }
            }
            0x802A8BB4 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8BB8;
            }
            0x802A8BB8 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[30] as i32);
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8BCC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8BC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8bc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8BC8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8BC8); return;
            }
            0x802A8BCC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[30] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A8BE4;
                } else {
                    cur_pc = 0x802A8BD8;
                }
            }
            0x802A8BD8 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8BE4;
                } else {
                    cur_pc = 0x802A8BE0;
                }
            }
            0x802A8BE0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8BE0); return;
            }
            0x802A8BE4 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8BF4u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8BF4 => {
                cyc += 2;
                n.r[10] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                cur_pc = 0x802A8BF8;
            }
            0x802A8BF8 => {
                cyc += 3;
                n.r[21] = ((n.r[7] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8C48; return;
                } else {
                    cur_pc = 0x802A8C04;
                }
            }
            0x802A8C04 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[25] as i32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8C18;
                } else {
                    cur_pc = 0x802A8C14;
                }
            }
            0x802A8C14 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8C14); return;
            }
            0x802A8C18 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8C30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8C24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8c24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8C24 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A8C30;
                } else {
                    cur_pc = 0x802A8C2C;
                }
            }
            0x802A8C2C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8C2C); return;
            }
            0x802A8C30 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8C40u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8C40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8C98; return;
                } else {
                    cur_pc = 0x802A8C48;
                }
            }
            0x802A8C48 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A8C54;
                } else {
                    cur_pc = 0x802A8C50;
                }
            }
            0x802A8C50 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8C54;
            }
            0x802A8C54 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[21] as i32, n.r[25] as i32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8C68;
                } else {
                    cur_pc = 0x802A8C64;
                }
            }
            0x802A8C64 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8C64); return;
            }
            0x802A8C68 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8C80; return;
                } else {
                    cur_pc = 0x802A8C74;
                }
            }
            0x802A8C74 => {
                cyc += 2;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8C80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8C7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8c7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8C7C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A8C7C); return;
            }
            0x802A8C80 => {
                cyc += 4;
                n.r[21] = n.lo;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF802A8C90u64;
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802A8C90 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A8C98;
            }
            0x802A8C98 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r[11];
                n.r[7] = n.r[10];
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8CCC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.r[1] = 0x7u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.r[10] = ((n.r[8] as i32) >> 5) as i64 as u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[11] = ((n.r[9] as i32) >> 5) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8D50; return;
                } else {
                    cur_pc = 0x802A8CF8;
                }
            }
            0x802A8CF8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (1000i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A8D18;
                } else {
                    cur_pc = 0x802A8D08;
                }
            }
            0x802A8D08 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8DA0; return;
                } else {
                    cur_pc = 0x802A8D10;
                }
            }
            0x802A8D10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8D50; return;
                } else {
                    cur_pc = 0x802A8D18;
                }
            }
            0x802A8D18 => {
                cyc += 3;
                n.r[1] = 0x12u64;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = if (n.r[11] as i64) < (900i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8D34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8D24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8d24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8D24 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8DA0;
                } else {
                    cur_pc = 0x802A8D2C;
                }
            }
            0x802A8D2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A8D50;
                } else {
                    cur_pc = 0x802A8D34;
                }
            }
            0x802A8D34 => {
                cyc += 3;
                n.r[1] = 0xDu64;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = if (n.r[11] as i64) < (1100i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A8D50;
                } else {
                    cur_pc = 0x802A8D40;
                }
            }
            0x802A8D40 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8DA0;
                } else {
                    cur_pc = 0x802A8D48;
                }
            }
            0x802A8D48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A8D50;
                } else {
                    cur_pc = 0x802A8D50;
                }
            }
            0x802A8D50 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x18D0)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8DA0;
                } else {
                    cur_pc = 0x802A8D64;
                }
            }
            0x802A8D64 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x18CE)) as i16 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8DA0;
                } else {
                    cur_pc = 0x802A8D78;
                }
            }
            0x802A8D78 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x18CC)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A8DA0;
                } else {
                    cur_pc = 0x802A8D8C;
                }
            }
            0x802A8D8C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x18CA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8F94; return;
                } else {
                    cur_pc = 0x802A8DA0;
                }
            }
            0x802A8DA0 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8DC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A8DB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8db4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8DB4 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A8DC4;
                } else {
                    cur_pc = 0x802A8DBC;
                }
            }
            0x802A8DBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802A8DC8;
                } else {
                    cur_pc = 0x802A8DC4;
                }
            }
            0x802A8DC4 => {
                cyc += 2;
                n.r[12] = n.r[24];
                cur_pc = 0x802A8DC8;
            }
            0x802A8DC8 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x1908)) as i32 as i64 as u64;
                cur_pc = 0x802A8DD0;
            }
            0x802A8DD0 => {
                cyc += 3;
                n.r[3] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[3] != n.r[12];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A8DD0; return; }
                    cur_pc = 0x802A8DD0;
                } else {
                    cur_pc = 0x802A8DDC;
                }
            }
            0x802A8DDC => {
                cyc += 22;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[8] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.r[8] = n.r8((n.r[2] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r[8] | n.r[1];
                n.r[8] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[3] = n.r[3] | n.r[1];
                n.r[3] = ((n.r[3] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[3] as u32);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[9] = n.r8((n.r[2] as u32).wrapping_add(0x6)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[1];
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A8E34u64;
                n.w32(n.r[17] as u32, n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8e34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8E34 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.r[4] = n.r[8];
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                cur_pc = 0x802A8EB4;
            }
            0x802A8EB4 => {
                cyc += 3;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[8] = 0xF0000u64;
                n.cycles = cyc; n.pc = 0x802A8EBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8ebc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8EBC => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x4240u64;
                n.w32((n.r[28] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x8), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0xC), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x10), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x14), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x18), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x20), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.r[5] = n.r[3];
                n.r[6] = n.r[9];
                n.r[7] = 0x13u64;
                n.r[31] = 0xFFFFFFFF802A8EFCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802AC6FC; return;
            }
            0x802A8EFC => {
                cyc += 5;
                n.r[4] = 0x1u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802A8F10u64;
                n.r[7] = 0x6Cu64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8f10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8F10 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802A8F90;
            }
            0x802A8F90 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802A8F94;
            }
            0x802A8F94 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a8fb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A8FB4 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x2C0B)) as u64;
                cur_pc = 0x802A8FBC;
            }
            0x802A8FBC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802A8FE4;
                } else {
                    cur_pc = 0x802A8FCC;
                }
            }
            0x802A8FCC => {
                cyc += 7;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x440C));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_sub(0x440C));
                cur_pc = 0x802A8FE4;
            }
            0x802A8FE4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A8FF4 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x9F)) as u64;
                cur_pc = 0x802A8FF8;
            }
            0x802A8FF8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x67u64;
                let b_taken = n.r[2] != n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802A9028;
                } else {
                    cur_pc = 0x802A9008;
                }
            }
            0x802A9008 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A9028;
                } else {
                    cur_pc = 0x802A901C;
                }
            }
            0x802A901C => {
                cyc += 4;
                n.r[2] = 0x8u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C09), n.r[2] as u8);
                cur_pc = 0x802A9028;
            }
            0x802A9028 => {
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

pub fn f_802a9038(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9038 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x2C12)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[1] as u32).wrapping_sub(0x2C11), n.r[2] as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x2C10), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x2C68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x2C64), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2C60), n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x2C58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2C54), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2C50), n.r[2] as u32);
                n.r[2] = n.r32((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[2] = n.r32((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[2] = n.r32((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802A90B8;
            }
            0x802A90B8 => {
                cyc += 11;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x2C0E)) as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C0D), n.r[2] as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x2C0C), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x2C16)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C15), n.r[2] as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x2C14), n.r[2] as u8);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a90e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A90E4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r16(n.r[3] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A90FC;
                }
            }
            0x802A90FC => {
                cyc += 3;
                n.r[2] = n.r16((n.r[3] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A9108;
                }
            }
            0x802A9108 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[3] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A9114;
                }
            }
            0x802A9114 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[3] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A9120;
                }
            }
            0x802A9120 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A912C;
                }
            }
            0x802A912C => {
                cyc += 3;
                n.r[2] = n.r16((n.r[3] as u32).wrapping_add(0xA)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9148;
                } else {
                    cur_pc = 0x802A9138;
                }
            }
            0x802A9138 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF0), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802A9150;
                } else {
                    cur_pc = 0x802A9148;
                }
            }
            0x802A9148 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF0), 0u64 as u8);
                cur_pc = 0x802A9150;
            }
            0x802A9150 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A9164 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = if (n.r[9] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9188; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9184; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9184(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9184 => {
                cyc += 2;
                n.r[9] = 0x2u64;
                cur_pc = 0x802A9188;
            }
            0x802A9188 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = if (n.r[10] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A919C;
                } else {
                    cur_pc = 0x802A9198;
                }
            }
            0x802A9198 => {
                cyc += 2;
                n.r[10] = 0x2u64;
                cur_pc = 0x802A919C;
            }
            0x802A919C => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = if (n.r[10] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A91B4;
                } else {
                    cur_pc = 0x802A91B0;
                }
            }
            0x802A91B0 => {
                cyc += 2;
                n.r[10] = 0x2u64;
                cur_pc = 0x802A91B4;
            }
            0x802A91B4 => {
                cyc += 9;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x3u64;
                n.divu(n.r[9] as u32, n.r[10] as u32);
                n.r[9] = n.lo;
                n.r[9] = n.lo;
                n.w8((n.r[28] as u32).wrapping_add(0x50), n.r[9] as u8);
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802A91DC;
                } else {
                    cur_pc = 0x802A91D8;
                }
            }
            0x802A91D8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A91D8); return;
            }
            0x802A91DC => {
                cyc += 4;
                n.r[10] = 0x0u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A91F0;
                } else {
                    cur_pc = 0x802A91EC;
                }
            }
            0x802A91EC => {
                cyc += 2;
                n.r[10] = n.r[9];
                cur_pc = 0x802A91F0;
            }
            0x802A91F0 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9204; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9200; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9200 => {
                cyc += 2;
                n.r[10] = n.r[9];
                cur_pc = 0x802A9204;
            }
            0x802A9204 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A9218;
                } else {
                    cur_pc = 0x802A9214;
                }
            }
            0x802A9214 => {
                cyc += 2;
                n.r[10] = n.r[9];
                cur_pc = 0x802A9218;
            }
            0x802A9218 => {
                cyc += 8;
                n.w8((n.r[28] as u32).wrapping_add(0x9F), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF3), n.r[10] as u8);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x2BF3)) as u64;
                n.r[1] = 0x66u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A9254;
                } else {
                    cur_pc = 0x802A9238;
                }
            }
            0x802A9238 => {
                cyc += 4;
                n.r[10] = n.r8(n.r[16] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A9254;
                } else {
                    cur_pc = 0x802A9248;
                }
            }
            0x802A9248 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), n.r[10] as u8);
                cur_pc = 0x802A9254;
            }
            0x802A9254 => {
                cyc += 3;
                n.r[1] = 0x9u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A92B8; return;
                } else {
                    cur_pc = 0x802A9260;
                }
            }
            0x802A9260 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A92B8; return;
                } else {
                    cur_pc = 0x802A9268;
                }
            }
            0x802A9268 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A92B8; return;
                } else {
                    cur_pc = 0x802A9270;
                }
            }
            0x802A9270 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A92B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9278; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9278 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A92B8;
                } else {
                    cur_pc = 0x802A9288;
                }
            }
            0x802A9288 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x2BF3)) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A92B8;
                } else {
                    cur_pc = 0x802A929C;
                }
            }
            0x802A929C => {
                cyc += 4;
                n.r[10] = n.r8(n.r[16] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A92B8;
                } else {
                    cur_pc = 0x802A92AC;
                }
            }
            0x802A92AC => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), n.r[10] as u8);
                cur_pc = 0x802A92B8;
            }
            0x802A92B8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A92C8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[25]);
                n.r[21] = n.r[8];
                n.r[22] = n.r[9];
                n.r[3] = n.r[11];
                n.r[2] = 0x0u64;
                cur_pc = 0x802A92FC;
            }
            0x802A92FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9304u64;
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9304(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9304 => {
                cyc += 8;
                n.r[15] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[21] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[22] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9324u64;
                n.r[10] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9B1C; return;
            }
            0x802A9324 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A92FC; return;
                } else {
                    cur_pc = 0x802A9334;
                }
            }
            0x802A9334 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802A9340;
            }
            0x802A9340 => {
                cyc += 3;
                n.r[11] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[11] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9368; return;
                } else {
                    cur_pc = 0x802A934C;
                }
            }
            0x802A934C => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9340; return; }
                    cur_pc = 0x802A9340;
                } else {
                    cur_pc = 0x802A9358;
                }
            }
            0x802A9358 => {
                cyc += 3;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[10];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9340; return; }
                    cur_pc = 0x802A9340;
                } else {
                    cur_pc = 0x802A9364;
                }
            }
            0x802A9364 => {
                cyc += 2;
                n.w8(n.r[8] as u32, n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x802A9368; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9368(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9368 => {
                cyc += 18;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFD3EA)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[13] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x2), n.r[14] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x3), n.r[15] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A93B0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.r[31] = 0xFFFFFFFF802A93E0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[20]);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802A93E0 => {
                cyc += 10;
                n.r[15] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9408u64;
                n.r[19] = ((n.r[10] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9408 => {
                cyc += 9;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[20] as u32);
                n.fpu_s(36, 0, 0, 0);
                n.r[20] = n.fpu_mfc1(0);
                n.r[20] = ((n.r[19] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A942Cu64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9B1C; return;
            }
            0x802A942C => {
                cyc += 4;
                n.r[17] = ((n.r[20] as u32).wrapping_add(0xFFFFFFE2)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A944C;
                } else {
                    cur_pc = 0x802A943C;
                }
            }
            0x802A943C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9444u64;
                n.cycles = cyc; n.pc = 0x802A9540; return;
            }
            0x802A9444 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[20];
                if b_taken {
                    cur_pc = 0x802A9460;
                } else {
                    cur_pc = 0x802A944C;
                }
            }
            0x802A944C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3EE)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[16] = 0x0u64;
                n.w8(n.r[15] as u32, n.r[16] as u8);
                cur_pc = 0x802A9460;
            }
            0x802A9460 => {
                cyc += 17;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD398)) as i32 as i64 as u64;
                n.r[16] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a94a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A94A4 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[30]);
                n.r[14] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[7] = n.r16(n.r[20] as u32) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A94E4u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802ACE38; return;
            }
            0x802A94E4 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[13] = n.r[7];
                n.r[14] = n.r[9];
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A9514 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = (n.r[19] as i64) < 0;
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802A9530;
                } else {
                    cur_pc = 0x802A9520;
                }
            }
            0x802A9520 => {
                cyc += 3;
                n.r[1] = if (n.r[19] as i64) < (577i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9530;
                } else {
                    cur_pc = 0x802A952C;
                }
            }
            0x802A952C => {
                cyc += 2;
                n.r[19] = 0x240u64;
                cur_pc = 0x802A9530;
            }
            0x802A9530 => {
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

pub fn f_802a9540(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9540 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.r[31] = 0xFFFFFFFF802A9558u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[7]);
                n.cycles = cyc; n.pc = 0x802A9514; return;
            }
            0x802A9558 => {
                cyc += 19;
                n.r[11] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[19] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[16] = 0x2u64;
                n.w32(n.r[6] as u32, n.r[16] as u32);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3EE)) as i32 as i64 as u64;
                n.w32(n.r[7] as u32, n.r[10] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[16] = 0x1u64;
                n.w8(n.r[15] as u32, n.r[16] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a95a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A95A4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[16] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[18]);
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[16] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.fpu_lwc1(0, n.r[22] as u32);
                n.r[17] = ((n.r[16] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                cur_pc = 0x802A9624;
            }
            0x802A9624 => {
                cyc += 9;
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[22] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9648u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9648(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9648 => {
                cyc += 8;
                n.r[15] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9668u64;
                n.r[10] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9B1C; return;
            }
            0x802A9668 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD398)) as i32 as i64 as u64;
                n.r[16] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x9u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A969C;
                } else {
                    cur_pc = 0x802A9680;
                }
            }
            0x802A9680 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7C49)) as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x802A969C;
                } else {
                    cur_pc = 0x802A9690;
                }
            }
            0x802A9690 => {
                cyc += 4;
                n.r[16] = ((n.r[11] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (1701i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A96A8;
                } else {
                    cur_pc = 0x802A96A0;
                }
            }
            0x802A969C => {
                cyc += 2;
                n.r[1] = if (n.r[11] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                cur_pc = 0x802A96A0;
            }
            0x802A96A0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A96D0;
                } else {
                    cur_pc = 0x802A96A8;
                }
            }
            0x802A96A8 => {
                cyc += 2;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A96B4;
                } else {
                    cur_pc = 0x802A96B0;
                }
            }
            0x802A96B0 => {
                cyc += 2;
                n.r[17] = 0x0u64;
                cur_pc = 0x802A96B4;
            }
            0x802A96B4 => {
                cyc += 7;
                n.w32(n.r[15] as u32, n.r[17] as u32);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3EE)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[16] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[15] as u32, n.r[16] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A96D8; return;
                } else {
                    cur_pc = 0x802A96D0;
                }
            }
            0x802A96D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A96D8u64;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802A9710; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a96d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A96D8 => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9710(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9710 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[23]);
                n.r[13] = ((n.r[16] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[23] as u32);
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[23] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[23] as u32) as u64;
                let b_taken = (n.r[22] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9794;
                } else {
                    cur_pc = 0x802A9790;
                }
            }
            0x802A9790 => {
                cyc += 2;
                n.r[22] = (0u32.wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9794;
            }
            0x802A9794 => {
                cyc += 3;
                n.r[1] = if (n.r[23] as i64) < (n.r[22] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9904; return;
                } else {
                    cur_pc = 0x802A97A0;
                }
            }
            0x802A97A0 => {
                cyc += 4;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_sub(0x2BF5)) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A98CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A97B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a97b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A97B0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = n.fpu_mfc1(4);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                cur_pc = 0x802A9830;
            }
            0x802A9830 => {
                cyc += 7;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xCu64;
                n.r[31] = 0xFFFFFFFF802A984Cu64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a984c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A984C => {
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
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802A98CC;
            }
            0x802A98CC => {
                cyc += 9;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[23] as u32) as u64;
                n.r[10] = n.r[11];
                n.divu(n.r[22] as u32, n.r[23] as u32);
                n.r[22] = n.lo;
                n.r[19] = n.lo;
                let b_taken = n.r[23] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A98F4; return;
                } else {
                    cur_pc = 0x802A98F0;
                }
            }
            0x802A98F0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A98F0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a98f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A98F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A98FCu64;
                n.cycles = cyc; n.pc = 0x802A9540; return;
            }
            0x802A98FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A9918;
                } else {
                    cur_pc = 0x802A9904;
                }
            }
            0x802A9904 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3EE)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[16] = 0x0u64;
                n.w8(n.r[15] as u32, n.r[16] as u8);
                cur_pc = 0x802A9918;
            }
            0x802A9918 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A992C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[30]);
                n.r[19] = n.r[17];
                n.r[2] = 0x0u64;
                cur_pc = 0x802A9944;
            }
            0x802A9944 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A994Cu64;
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802A994C => {
                cyc += 3;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9958u64;
                n.r[9] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9F24; return;
            }
            0x802A9958 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A996C; return;
                } else {
                    cur_pc = 0x802A9960;
                }
            }
            0x802A9960 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9968u64;
                n.cycles = cyc; n.pc = 0x802AA094; return;
            }
            0x802A9968 => {
                cyc += 2;
                n.r[14] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A996C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a996c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A996C => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3EA)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[14] as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[17] as u32, n.r[11] as u32);
                n.w32((n.r[17] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[1];
                n.w8(n.r[9] as u32, n.r[30] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9944; return;
                } else {
                    cur_pc = 0x802A99A8;
                }
            }
            0x802A99A8 => {
                cyc += 21;
                n.r[21] = n.r32((n.r[19] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) >> 1) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[21] as u32);
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x3u64;
                n.divu(n.r[9] as u32, n.r[10] as u32);
                n.r[9] = n.lo;
                n.r[9] = n.lo;
                n.w8((n.r[28] as u32).wrapping_add(0x50), n.r[9] as u8);
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9A00;
                } else {
                    cur_pc = 0x802A99FC;
                }
            }
            0x802A99FC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A99FC); return;
            }
            0x802A9A00 => {
                cyc += 2;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802A9A04;
            }
            0x802A9A04 => {
                cyc += 3;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9A2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9A10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9a10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9A10 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802A9A04; return;
                } else {
                    cur_pc = 0x802A9A1C;
                }
            }
            0x802A9A1C => {
                cyc += 3;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802A9A04; return;
                } else {
                    cur_pc = 0x802A9A28;
                }
            }
            0x802A9A28 => {
                cyc += 2;
                n.w8(n.r[8] as u32, n.r[24] as u8);
                cur_pc = 0x802A9A2C;
            }
            0x802A9A2C => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3EA)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[10] as u8);
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x2), n.r[10] as u8);
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x3), n.r[10] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A9A60 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[19] = n.r[17];
                n.r[2] = 0x0u64;
                cur_pc = 0x802A9A70;
            }
            0x802A9A70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9A78u64;
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802A9A78 => {
                cyc += 4;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9A88u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9B), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A9B1C; return;
            }
            0x802A9A88 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[17] as u32, n.r[11] as u32);
                n.w32((n.r[17] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[1];
                n.w8(n.r[9] as u32, n.r[30] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9A70; return; }
                    cur_pc = 0x802A9A70;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9AB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9ab4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9AB4 => {
                cyc += 22;
                n.r[21] = n.r32((n.r[19] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) >> 1) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[21] as u32);
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x3u64;
                n.divu(n.r[9] as u32, n.r[10] as u32);
                n.r[9] = n.lo;
                n.r[9] = n.lo;
                n.w8((n.r[28] as u32).wrapping_add(0x50), n.r[9] as u8);
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802A9B10;
                } else {
                    cur_pc = 0x802A9B0C;
                }
            }
            0x802A9B0C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A9B0C); return;
            }
            0x802A9B10 => {
                cyc += 3;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C70), 0u64 as u16);
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C6C), 0u64 as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A9B1C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[30]);
                n.r[31] = 0xFFFFFFFF802A9B58u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9DC0; return;
            }
            0x802A9B58 => {
                cyc += 3;
                n.r[16] = n.r[11];
                n.r[31] = 0xFFFFFFFF802A9B64u64;
                n.r[17] = n.r[30];
                n.cycles = cyc; n.pc = 0x802A9F24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9B64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9B6Cu64;
                n.r[12] = n.r[11];
                n.cycles = cyc; n.pc = 0x802AA094; return;
            }
            0x802A9B6C => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0x5F50000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9BC0; return;
                } else {
                    cur_pc = 0x802A9B74;
                }
            }
            0x802A9B74 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xE0FFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0x5F50000u64;
                if b_taken {
                    cur_pc = 0x802A9B98;
                } else {
                    cur_pc = 0x802A9B80;
                }
            }
            0x802A9B80 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xE0FFu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A9B98;
                } else {
                    cur_pc = 0x802A9B8C;
                }
            }
            0x802A9B8C => {
                cyc += 3;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9C34; return;
                } else {
                    cur_pc = 0x802A9B98;
                }
            }
            0x802A9B98 => {
                cyc += 4;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[16] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9BAC;
                } else {
                    cur_pc = 0x802A9BA8;
                }
            }
            0x802A9BA8 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9BAC;
            }
            0x802A9BAC => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9BB8;
                } else {
                    cur_pc = 0x802A9BB4;
                }
            }
            0x802A9BB4 => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9BB8;
            }
            0x802A9BB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9C00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9BC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9bc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9BC0 => {
                cyc += 4;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9BD4;
                } else {
                    cur_pc = 0x802A9BD0;
                }
            }
            0x802A9BD0 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9BD4;
            }
            0x802A9BD4 => {
                cyc += 2;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9BE0;
                } else {
                    cur_pc = 0x802A9BDC;
                }
            }
            0x802A9BDC => {
                cyc += 2;
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9BE0;
            }
            0x802A9BE0 => {
                cyc += 3;
                n.r[18] = ((n.r[16] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9BF0;
                } else {
                    cur_pc = 0x802A9BEC;
                }
            }
            0x802A9BEC => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9BF0;
            }
            0x802A9BF0 => {
                cyc += 3;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[18] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A9C00;
                } else {
                    cur_pc = 0x802A9BFC;
                }
            }
            0x802A9BFC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9C2C; return;
                } else {
                    cur_pc = 0x802A9C04;
                }
            }
            0x802A9C00 => {
                cyc += 2;
                n.r[1] = if (n.r[15] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                cur_pc = 0x802A9C04;
            }
            0x802A9C04 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9C18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9C0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9c0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9C0C => {
                cyc += 3;
                n.r[11] = n.r[12];
                let b_taken = 0u64 == 0u64;
                n.r[30] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802A9C38;
                } else {
                    cur_pc = 0x802A9C18;
                }
            }
            0x802A9C18 => {
                cyc += 5;
                n.r[11] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9B), n.r[11] as u8);
                n.r[11] = n.r[16];
                let b_taken = 0u64 == 0u64;
                n.r[30] = n.r[17];
                if b_taken {
                    cur_pc = 0x802A9C34;
                } else {
                    cur_pc = 0x802A9C2C;
                }
            }
            0x802A9C2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9C34u64;
                n.cycles = cyc; n.pc = 0x802A9CAC; return;
            }
            0x802A9C34 => {
                cyc += 2;
                n.r[14] = 0x0u64;
                cur_pc = 0x802A9C38;
            }
            0x802A9C38 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3EA)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[14] as u8);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3F2)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.w8(n.r[15] as u32, n.r[30] as u8);
                if b_taken {
                    cur_pc = 0x802A9C60;
                } else {
                    cur_pc = 0x802A9C5C;
                }
            }
            0x802A9C5C => {
                cyc += 2;
                n.r[11] = 0x0u64;
                cur_pc = 0x802A9C60;
            }
            0x802A9C60 => {
                cyc += 19;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3A8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9cac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9CAC => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x4400)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x43FC)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (140i64) { 1 } else { 0 };
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                let b_taken = n.r[1] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9DA0; return;
                } else {
                    cur_pc = 0x802A9CE4;
                }
            }
            0x802A9CE4 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[5] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802A9CF4;
                } else {
                    cur_pc = 0x802A9CF0;
                }
            }
            0x802A9CF0 => {
                cyc += 2;
                n.r[5] = 0x3u64;
                cur_pc = 0x802A9CF4;
            }
            0x802A9CF4 => {
                cyc += 9;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = 0x14u64;
                n.multu(n.r[5] as u32, n.r[4] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x43F8)) as i32 as i64 as u64;
                n.r[5] = n.lo;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9DA0; return;
                } else {
                    cur_pc = 0x802A9D18;
                }
            }
            0x802A9D18 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFBBD8)) as i32 as i64 as u64;
                n.r[6] = 0x14u64;
                cur_pc = 0x802A9D24;
            }
            0x802A9D24 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9D44; return;
                } else {
                    cur_pc = 0x802A9D2C;
                }
            }
            0x802A9D2C => {
                cyc += 6;
                n.r[7] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[7] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9D24; return; }
                    cur_pc = 0x802A9D24;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9D44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9d44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9D44 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x43F8)) as i32 as i64 as u64;
                n.r[4] = n.r[5];
                n.r[6] = 0x14u64;
                cur_pc = 0x802A9D54;
            }
            0x802A9D54 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    cur_pc = 0x802A9D74;
                } else {
                    cur_pc = 0x802A9D5C;
                }
            }
            0x802A9D5C => {
                cyc += 6;
                n.r[7] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[7] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9D54; return; }
                    cur_pc = 0x802A9D54;
                } else {
                    cur_pc = 0x802A9D74;
                }
            }
            0x802A9D74 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFBBD8)) as i32 as i64 as u64;
                n.r[4] = 0x14u64;
                cur_pc = 0x802A9D80;
            }
            0x802A9D80 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802A9DA0;
                } else {
                    cur_pc = 0x802A9D88;
                }
            }
            0x802A9D88 => {
                cyc += 6;
                n.r[6] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x4), n.r[6] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9D80; return; }
                    cur_pc = 0x802A9D80;
                } else {
                    cur_pc = 0x802A9DA0;
                }
            }
            0x802A9DA0 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9dc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9DC0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[16]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[25]);
                n.r[11] = 0x5F50000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r[11] | 0xE0FFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7828)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x782C)) as i32 as i64 as u64;
                n.r[3] = (n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                cur_pc = 0x802A9E40;
            }
            0x802A9E40 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802A9E44;
            }
            0x802A9E44 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9EC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9E4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9e4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9E4C => {
                cyc += 11;
                n.r[17] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9E78u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802A9E78 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9E44; return;
                } else {
                    cur_pc = 0x802A9E80;
                }
            }
            0x802A9E80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9E88u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802A9E88 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9E44; return;
                } else {
                    cur_pc = 0x802A9E90;
                }
            }
            0x802A9E90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9E98u64;
                n.cycles = cyc; n.pc = 0x802AA2E4; return;
            }
            0x802A9E98 => {
                cyc += 3;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A9EA8;
                } else {
                    cur_pc = 0x802A9EA4;
                }
            }
            0x802A9EA4 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A9EA8;
            }
            0x802A9EA8 => {
                cyc += 3;
                n.r[1] = if n.r[3] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9E44; return;
                } else {
                    cur_pc = 0x802A9EB4;
                }
            }
            0x802A9EB4 => {
                cyc += 4;
                n.r[11] = n.r[2];
                n.r[3] = n.r[4];
                let b_taken = 0u64 == 0u64;
                n.r[30] = n.r8((n.r[15] as u32).wrapping_sub(0x4)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9E44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9EC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9ec4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9EC4 => {
                cyc += 24;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9f24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9F24 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[15]);
                n.r[11] = 0x5F50000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[25]);
                n.r[11] = n.r[11] | 0xE0FFu64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFBBEC)) as i32 as i64 as u64;
                n.r[6] = n.r[24];
                n.r[3] = (n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBDB0)) as i32 as i64 as u64;
                cur_pc = 0x802A9FA4;
            }
            0x802A9FA4 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802A9FA8;
            }
            0x802A9FA8 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA034; return;
                } else {
                    cur_pc = 0x802A9FB0;
                }
            }
            0x802A9FB0 => {
                cyc += 3;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x36)) as u64;
                let b_taken = n.r[5] == n.r[6];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A9FA8; return; }
                    cur_pc = 0x802A9FA8;
                } else {
                    n.cycles = cyc; n.pc = 0x802A9FBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a9fbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A9FBC => {
                cyc += 11;
                n.r[17] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A9FE8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802A9FE8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9FA8; return;
                } else {
                    cur_pc = 0x802A9FF0;
                }
            }
            0x802A9FF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A9FF8u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802A9FF8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9FA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

