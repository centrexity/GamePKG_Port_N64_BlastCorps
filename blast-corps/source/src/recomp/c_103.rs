// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802B503C {
            if v_pc < 0x802B48AC {
                if v_pc < 0x802B4430 {
                    if v_pc < 0x802B420C {
                        if v_pc >= 0x802B4048 && v_pc <= 0x802B40D4 { f_802b4048(n); }
                        else                         if v_pc >= 0x802B40F0 && v_pc <= 0x802B4180 { f_802b40f0(n); }
                        else                         if v_pc >= 0x802B418C && v_pc <= 0x802B418C { f_802b418c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B420C && v_pc <= 0x802B42A0 { f_802b420c(n); }
                        else                         if v_pc >= 0x802B42B4 && v_pc <= 0x802B4318 { f_802b42b4(n); }
                        else                         if v_pc >= 0x802B432C && v_pc <= 0x802B432C { f_802b432c(n); }
                        else                         if v_pc >= 0x802B43A8 && v_pc <= 0x802B4420 { f_802b43a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B4630 {
                        if v_pc >= 0x802B4430 && v_pc <= 0x802B44D4 { f_802b4430(n); }
                        else                         if v_pc >= 0x802B44E4 && v_pc <= 0x802B4574 { f_802b44e4(n); }
                        else                         if v_pc >= 0x802B4588 && v_pc <= 0x802B4620 { f_802b4588(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B4630 && v_pc <= 0x802B46B0 { f_802b4630(n); }
                        else                         if v_pc >= 0x802B46C4 && v_pc <= 0x802B4750 { f_802b46c4(n); }
                        else                         if v_pc >= 0x802B4758 && v_pc <= 0x802B47D4 { f_802b4758(n); }
                        else                         if v_pc >= 0x802B4808 && v_pc <= 0x802B48A4 { f_802b4808(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B4CDC {
                    if v_pc < 0x802B4AAC {
                        if v_pc >= 0x802B48AC && v_pc <= 0x802B48FC { f_802b48ac(n); }
                        else                         if v_pc >= 0x802B495C && v_pc <= 0x802B49DC { f_802b495c(n); }
                        else                         if v_pc >= 0x802B4A00 && v_pc <= 0x802B4A9C { f_802b4a00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B4AAC && v_pc <= 0x802B4B24 { f_802b4aac(n); }
                        else                         if v_pc >= 0x802B4B3C && v_pc <= 0x802B4BCC { f_802b4b3c(n); }
                        else                         if v_pc >= 0x802B4BD4 && v_pc <= 0x802B4C78 { f_802b4bd4(n); }
                        else                         if v_pc >= 0x802B4C80 && v_pc <= 0x802B4CD8 { f_802b4c80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B4E28 {
                        if v_pc >= 0x802B4CDC && v_pc <= 0x802B4D80 { f_802b4cdc(n); }
                        else                         if v_pc >= 0x802B4D88 && v_pc <= 0x802B4DEC { f_802b4d88(n); }
                        else                         if v_pc >= 0x802B4DF4 && v_pc <= 0x802B4E20 { f_802b4df4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B4E28 && v_pc <= 0x802B4E28 { f_802b4e28(n); }
                        else                         if v_pc >= 0x802B4EA4 && v_pc <= 0x802B4F38 { f_802b4ea4(n); }
                        else                         if v_pc >= 0x802B4F4C && v_pc <= 0x802B4F9C { f_802b4f4c(n); }
                        else                         if v_pc >= 0x802B4FA8 && v_pc <= 0x802B5028 { f_802b4fa8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802B5874 {
                if v_pc < 0x802B5458 {
                    if v_pc < 0x802B5224 {
                        if v_pc >= 0x802B503C && v_pc <= 0x802B50BC { f_802b503c(n); }
                        else                         if v_pc >= 0x802B50E8 && v_pc <= 0x802B5178 { f_802b50e8(n); }
                        else                         if v_pc >= 0x802B5198 && v_pc <= 0x802B521C { f_802b5198(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B5224 && v_pc <= 0x802B5294 { f_802b5224(n); }
                        else                         if v_pc >= 0x802B52A4 && v_pc <= 0x802B5318 { f_802b52a4(n); }
                        else                         if v_pc >= 0x802B5320 && v_pc <= 0x802B539C { f_802b5320(n); }
                        else                         if v_pc >= 0x802B53B0 && v_pc <= 0x802B5444 { f_802b53b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B5608 {
                        if v_pc >= 0x802B5458 && v_pc <= 0x802B54D8 { f_802b5458(n); }
                        else                         if v_pc >= 0x802B54EC && v_pc <= 0x802B557C { f_802b54ec(n); }
                        else                         if v_pc >= 0x802B558C && v_pc <= 0x802B5604 { f_802b558c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B5608 && v_pc <= 0x802B5684 { f_802b5608(n); }
                        else                         if v_pc >= 0x802B568C && v_pc <= 0x802B571C { f_802b568c(n); }
                        else                         if v_pc >= 0x802B5730 && v_pc <= 0x802B57C4 { f_802b5730(n); }
                        else                         if v_pc >= 0x802B57C8 && v_pc <= 0x802B5814 { f_802b57c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B5C2C {
                    if v_pc < 0x802B5A2C {
                        if v_pc >= 0x802B5874 && v_pc <= 0x802B58E4 { f_802b5874(n); }
                        else                         if v_pc >= 0x802B5900 && v_pc <= 0x802B5980 { f_802b5900(n); }
                        else                         if v_pc >= 0x802B598C && v_pc <= 0x802B5A0C { f_802b598c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B5A2C && v_pc <= 0x802B5ABC { f_802b5a2c(n); }
                        else                         if v_pc >= 0x802B5AD0 && v_pc <= 0x802B5B08 { f_802b5ad0(n); }
                        else                         if v_pc >= 0x802B5B1C && v_pc <= 0x802B5B1C { f_802b5b1c(n); }
                        else                         if v_pc >= 0x802B5B98 && v_pc <= 0x802B5C1C { f_802b5b98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B5E24 {
                        if v_pc >= 0x802B5C2C && v_pc <= 0x802B5CAC { f_802b5c2c(n); }
                        else                         if v_pc >= 0x802B5CD8 && v_pc <= 0x802B5D64 { f_802b5cd8(n); }
                        else                         if v_pc >= 0x802B5D78 && v_pc <= 0x802B5E10 { f_802b5d78(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B5E24 && v_pc <= 0x802B5EBC { f_802b5e24(n); }
                        else                         if v_pc >= 0x802B5ECC && v_pc <= 0x802B5F4C { f_802b5ecc(n); }
                        else                         if v_pc >= 0x802B5F60 && v_pc <= 0x802B5FAC { f_802b5f60(n); }
                        else                         if v_pc >= 0x802B5FDC && v_pc <= 0x802B5FDC { f_802b5fdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802B4048 || nxt > 0x802B5FDC { return; }
    }
}

pub fn f_802b4048(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4048 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC1C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802B4064;
                } else {
                    cur_pc = 0x802B405C;
                }
            }
            0x802B405C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3A98u64;
                if b_taken {
                    cur_pc = 0x802B408C;
                } else {
                    cur_pc = 0x802B4064;
                }
            }
            0x802B4064 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x7D0u64;
                if b_taken {
                    cur_pc = 0x802B408C;
                } else {
                    cur_pc = 0x802B406C;
                }
            }
            0x802B406C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC23)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802B4088;
                } else {
                    cur_pc = 0x802B4080;
                }
            }
            0x802B4080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3A98u64;
                if b_taken {
                    cur_pc = 0x802B408C;
                } else {
                    cur_pc = 0x802B4088;
                }
            }
            0x802B4088 => {
                cyc += 2;
                n.r[2] = 0x7D0u64;
                cur_pc = 0x802B408C;
            }
            0x802B408C => {
                cyc += 7;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE3A8)) as i32 as i64 as u64;
                n.w16(n.r[3] as u32, n.r[2] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B40A8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B40C4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802B40C4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B40D4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B40F0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b40f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B40F0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B4100 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B4180u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802B4180 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B418Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b418c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B418C => {
                cyc += 33;
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF38u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFED4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x1C2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFED4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x1C2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE3Eu64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B420C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b420c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B420C => {
                cyc += 12;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B423Cu64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802B423C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B4278u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B4278 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B428Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B428C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B42A0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B42A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B42B4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b42b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B42B4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B42CCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B42CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B42E0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B42E0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B42F4u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B42F4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4304u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B4304 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B4318u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B4318 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B432Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b432c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B432C => {
                cyc += 31;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B43A8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802A6F00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b43a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B43A8 => {
                cyc += 24;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1877), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1876), 0u64 as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE788)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7840), 0u64 as u16);
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE780)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x4u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4408u64;
                n.r[11] = 0x2710u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B4408 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x4u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x32u64;
                n.r[31] = 0xFFFFFFFF802B4420u64;
                n.r[7] = 0x32u64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B4420 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4430u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B49AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4430(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4430 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4468u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B4468 => {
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
            0x802B448C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B44B4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B44B4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B44C4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B44C4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B44D4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B44D4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B44E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b44e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B44E4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B44F4u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B44F4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4504u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B4504 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4514u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B4514 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4524u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B4524 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4534u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B4534 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4544u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B4544 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4554u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B4554 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4564u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B4564 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4574u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B4574 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B4588u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4588 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B459Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B459C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B45B0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B45B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B45C4u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B45C4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802B45ECu64;
                n.r[5] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802B45EC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B45FC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4644; return;
                } else {
                    cur_pc = 0x802B4620;
                }
            }
            0x802B4620 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4644; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4630; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4630(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4630 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B4644;
                } else {
                    cur_pc = 0x802B4640;
                }
            }
            0x802B4640 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B4644;
            }
            0x802B4644 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B4658 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x1888)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1884)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4688u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B4688 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4690u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B4690 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B46A0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B46A0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B46B0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B46B0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b46c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B46C4 => {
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
                cur_pc = 0x802B46F4;
            }
            0x802B46F4 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802B4744;
            }
            0x802B4744 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4750u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B4750 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4758u64;
                n.cycles = cyc; n.pc = 0x802B568C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4758(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4758 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4784u64;
                n.r[5] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B4784 => {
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
            0x802B47D4 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[7] = 0x4u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4808u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4808(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4808 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B4818 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4854u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B4854 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4874u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802B4874 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4880u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B4880 => {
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
            0x802B48A4 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B48AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b48ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B48AC => {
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
                n.r[31] = 0xFFFFFFFF802B48E0u64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802B48E0 => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B48F4u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802B48F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B48FCu64;
                n.cycles = cyc; n.pc = 0x802B5814; return;
            }
            0x802B48FC => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[25] = 0x258u64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B495Cu64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b495c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B495C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4964u64;
                n.cycles = cyc; n.pc = 0x802B568C; return;
            }
            0x802B4964 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4990u64;
                n.r[5] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B4990 => {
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
            0x802B49AC => {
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
                cur_pc = 0x802B49DC;
            }
            0x802B49DC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802B4A00u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B47D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4a00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4A00 => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4A2Cu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802B4A2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4A34u64;
                n.r[5] = 0x8Fu64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802B4A34 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B4A48;
                } else {
                    cur_pc = 0x802B4A40;
                }
            }
            0x802B4A40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4A48u64;
                n.cycles = cyc; n.pc = 0x802B4EF8; return;
            }
            0x802B4A48 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4A60;
                } else {
                    cur_pc = 0x802B4A58;
                }
            }
            0x802B4A58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4A60u64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802B4A60 => {
                cyc += 6;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7840)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4A78u64;
                n.w16(n.r[15] as u32, n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x802B5814; return;
            }
            0x802B4A78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4A80u64;
                n.cycles = cyc; n.pc = 0x802B57C4; return;
            }
            0x802B4A80 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x14u64;
                n.r[31] = 0xFFFFFFFF802B4A9Cu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802B4A9C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1876)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4ABC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4AAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4aac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4AAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4AB4u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802B4AB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B4AC8;
                } else {
                    cur_pc = 0x802B4ABC;
                }
            }
            0x802B4ABC => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1876), n.r[9] as u8);
                cur_pc = 0x802B4AC8;
            }
            0x802B4AC8 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE784)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[13] as u32) as u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4AE8u64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B4AE8 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4AF4u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B4AF4 => {
                cyc += 5;
                n.r[1] = 0x44160000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B4B08u64;
                n.r[15] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B4B08 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1877)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4B24;
                } else {
                    cur_pc = 0x802B4B18;
                }
            }
            0x802B4B18 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B4B24u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE786)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B4B24 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4B3Cu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4b3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4B3C => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[25] = 0x258u64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4B74u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B4B74 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B4BB8;
                } else {
                    cur_pc = 0x802B4B9C;
                }
            }
            0x802B4B9C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B4BB0u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B4BB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B4BCC;
                } else {
                    cur_pc = 0x802B4BB8;
                }
            }
            0x802B4BB8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B4BCCu64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B4BCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4BD4u64;
                n.cycles = cyc; n.pc = 0x802B568C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4bd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4BD4 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D10)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x8u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x78u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B4C20u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B4C20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4C28u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802B4C28 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4C30u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802B4C30 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802B4C78;
                } else {
                    cur_pc = 0x802B4C40;
                }
            }
            0x802B4C40 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B4C60u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B4C60 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4CD8; return;
                } else {
                    cur_pc = 0x802B4C70;
                }
            }
            0x802B4C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4E20; return;
                } else {
                    cur_pc = 0x802B4C78;
                }
            }
            0x802B4C78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4C80u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4c80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4C80 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B4C90u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1877), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B4C90 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B4CA4;
                } else {
                    cur_pc = 0x802B4CA0;
                }
            }
            0x802B4CA0 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B4CA4;
            }
            0x802B4CA4 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B4CB4;
                } else {
                    cur_pc = 0x802B4CB0;
                }
            }
            0x802B4CB0 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B4CB4;
            }
            0x802B4CB4 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B4CC8;
                } else {
                    cur_pc = 0x802B4CC0;
                }
            }
            0x802B4CC0 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B4CC8;
            }
            0x802B4CC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4DBC; return;
                } else {
                    cur_pc = 0x802B4CD0;
                }
            }
            0x802B4CD0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4DBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4CDC; return;
                }
            }
            0x802B4CD8 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802B4CDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4cdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4CDC => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1877), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4D10;
                } else {
                    cur_pc = 0x802B4CF4;
                }
            }
            0x802B4CF4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B4D28;
                } else {
                    cur_pc = 0x802B4D10;
                }
            }
            0x802B4D10 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B4D28;
            }
            0x802B4D28 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4D50u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802B4D50 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1876), n.r[3] as u8);
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                n.r[1] = if (n.r[3] as i64) < (62i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4D88; return;
                } else {
                    cur_pc = 0x802B4D68;
                }
            }
            0x802B4D68 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (126i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B4D80;
                } else {
                    cur_pc = 0x802B4D70;
                }
            }
            0x802B4D70 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4DA8; return;
                } else {
                    cur_pc = 0x802B4D78;
                }
            }
            0x802B4D78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x7Du64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4DA8; return;
                } else {
                    cur_pc = 0x802B4D80;
                }
            }
            0x802B4D80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x3Eu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4DA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4D88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4d88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4D88 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (-44i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (-90i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B4DA4;
                } else {
                    cur_pc = 0x802B4D94;
                }
            }
            0x802B4D94 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4DA8;
                } else {
                    cur_pc = 0x802B4D9C;
                }
            }
            0x802B4D9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFA6u64;
                if b_taken {
                    cur_pc = 0x802B4DA8;
                } else {
                    cur_pc = 0x802B4DA4;
                }
            }
            0x802B4DA4 => {
                cyc += 2;
                n.r[3] = 0xFFFFFFFFFFFFFFD3u64;
                cur_pc = 0x802B4DA8;
            }
            0x802B4DA8 => {
                cyc += 3;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B4DB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x802B568C; return;
            }
            0x802B4DB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4E28; return;
                } else {
                    cur_pc = 0x802B4DBC;
                }
            }
            0x802B4DBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4DC4u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B4DC4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802B4DD8u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2730));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B4DD8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x187A), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B4DECu64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802B4DEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4DF4u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4df4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4DF4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B4DFCu64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x802B4DFC => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B4E18u64;
                n.r[24] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B4E18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4E28; return;
                } else {
                    cur_pc = 0x802B4E20;
                }
            }
            0x802B4E20 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1877), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B4E28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4e28(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4E28 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802B4EA4u64;
                n.r[5] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4ea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4EA4 => {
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
            0x802B4EF8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802B4F08u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B54EC; return;
            }
            0x802B4F08 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE788)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4F28;
                } else {
                    cur_pc = 0x802B4F1C;
                }
            }
            0x802B4F1C => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4F88; return;
                } else {
                    cur_pc = 0x802B4F28;
                }
            }
            0x802B4F28 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B4F88; return;
                } else {
                    cur_pc = 0x802B4F38;
                }
            }
            0x802B4F38 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE788)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B4F4Cu64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4f4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4F4C => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (14i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B4F88;
                } else {
                    cur_pc = 0x802B4F5C;
                }
            }
            0x802B4F5C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x30000u64;
                n.r[9] = n.r[9] | 0xD40u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x4u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B4F88u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B4F88 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x7840)) as i32 as i64 as u64;
                n.r[22] = n.r16(n.r[22] as u32) as i16 as i64 as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B50E8; return;
                } else {
                    cur_pc = 0x802B4F9C;
                }
            }
            0x802B4F9C => {
                cyc += 3;
                n.r[22] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B50E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4FA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b4fa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B4FA8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                cur_pc = 0x802B5028;
            }
            0x802B5028 => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xAu64;
                n.r[31] = 0xFFFFFFFF802B503Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b503c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B503C => {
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
                n.r[9] = 0x10000u64;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                cur_pc = 0x802B50BC;
            }
            0x802B50BC => {
                cyc += 11;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0xD4C0u64;
                n.r[21] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[12] = 0x2u64;
                n.r[11] = 0x4u64;
                n.r[10] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B50E8u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b50e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B50E8 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE780)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802B50FCu64;
                n.r[3] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x802A7CB0; return;
            }
            0x802B50FC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802B5178;
                } else {
                    cur_pc = 0x802B5104;
                }
            }
            0x802B5104 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC23)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B513C;
                } else {
                    cur_pc = 0x802B5118;
                }
            }
            0x802B5118 => {
                cyc += 7;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x272C));
                n.fpu_s(1, 0, 0, 2);
                n.fpu_mtc1(2, 0u32);
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B51C4; return;
                } else {
                    cur_pc = 0x802B5134;
                }
            }
            0x802B5134 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B51C4; return;
                } else {
                    cur_pc = 0x802B513C;
                }
            }
            0x802B513C => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC1C)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B5178;
                } else {
                    cur_pc = 0x802B5150;
                }
            }
            0x802B5150 => {
                cyc += 8;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2728));
                n.r[1] = 0x3F800000u64;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B51C4; return;
                } else {
                    cur_pc = 0x802B5170;
                }
            }
            0x802B5170 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B51C4; return;
                } else {
                    cur_pc = 0x802B5178;
                }
            }
            0x802B5178 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2724));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B51B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B5198; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5198 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B51C4;
                } else {
                    cur_pc = 0x802B51A8;
                }
            }
            0x802B51A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802B51C4;
                } else {
                    cur_pc = 0x802B51B0;
                }
            }
            0x802B51B0 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B51C4;
                } else {
                    cur_pc = 0x802B51C0;
                }
            }
            0x802B51C0 => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802B51C4;
            }
            0x802B51C4 => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE780)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.fpu_s(6, 0, 0, 0);
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B51E8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B51E8 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5284; return;
                } else {
                    cur_pc = 0x802B51F4;
                }
            }
            0x802B51F4 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5224; return;
                } else {
                    cur_pc = 0x802B51FC;
                }
            }
            0x802B51FC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B520Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B520C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B521Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B521C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5244; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B5224; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5224(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5224 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5234u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B5234 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5244u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B5244 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                n.r[4] = (n.r[21] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B5250;
                } else {
                    cur_pc = 0x802B524C;
                }
            }
            0x802B524C => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B5250;
            }
            0x802B5250 => {
                cyc += 5;
                n.r[4] = ((n.r[4] as u32) >> 1) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5264u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B5264 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5274u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B5274 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B527Cu64;
                n.r[21] = ((n.r[4] as u32) >> 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802B527C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5308; return;
                } else {
                    cur_pc = 0x802B5284;
                }
            }
            0x802B5284 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B52BC; return;
                } else {
                    cur_pc = 0x802B5294;
                }
            }
            0x802B5294 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B52A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b52a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B52A4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B52B4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B52B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B52DC;
                } else {
                    cur_pc = 0x802B52BC;
                }
            }
            0x802B52BC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B52CCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B52CC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B52DCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B52DC => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B52E8;
                } else {
                    cur_pc = 0x802B52E4;
                }
            }
            0x802B52E4 => {
                cyc += 2;
                n.r[14] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B52E8;
            }
            0x802B52E8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B52F8u64;
                n.r[3] = n.r[14];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B52F8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5308u64;
                n.r[3] = n.r[14];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B5308 => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = if (n.r[21] as i64) < (853i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[21] as i64) < (2219i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5328; return;
                } else {
                    cur_pc = 0x802B5318;
                }
            }
            0x802B5318 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5328; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B5320; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5320 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFCAB)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B532C;
                } else {
                    cur_pc = 0x802B5328;
                }
            }
            0x802B5328 => {
                cyc += 2;
                n.r[21] = 0x0u64;
                cur_pc = 0x802B532C;
            }
            0x802B532C => {
                cyc += 7;
                n.r[3] = 0x4Cu64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.fpu_mtc1(2, 0u32);
                n.r[21] = n.lo;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B534C;
                } else {
                    cur_pc = 0x802B5348;
                }
            }
            0x802B5348 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B5348); return;
            }
            0x802B534C => {
                cyc += 4;
                n.r[3] = n.r[21];
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B535Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802B535C => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x1877)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B54D8; return;
                } else {
                    cur_pc = 0x802B536C;
                }
            }
            0x802B536C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B537Cu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B537C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B54D8; return;
                } else {
                    cur_pc = 0x802B5388;
                }
            }
            0x802B5388 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B539Cu64;
                n.r[3] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B539C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B53B0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b53b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B53B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B53C4u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B53C4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                cur_pc = 0x802B5444;
            }
            0x802B5444 => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B5458u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5458(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5458 => {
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
                cur_pc = 0x802B54D8;
            }
            0x802B54D8 => {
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

pub fn f_802b54ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B54EC => {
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
                cur_pc = 0x802B556C;
            }
            0x802B556C => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5608; return;
                } else {
                    cur_pc = 0x802B557C;
                }
            }
            0x802B557C => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5608; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B558C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b558c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B558C => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5608; return;
                } else {
                    cur_pc = 0x802B559C;
                }
            }
            0x802B559C => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5608; return;
                } else {
                    cur_pc = 0x802B55A8;
                }
            }
            0x802B55A8 => {
                cyc += 2;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802B55AC;
            }
            0x802B55AC => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x1898)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFED4u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x1890)) as i32 as i64 as u64;
                n.r[6] = 0x190u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x5u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[8] = 0x32u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802B5604u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802B5604 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B5608; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5608 => {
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
                cur_pc = 0x802B5684;
            }
            0x802B5684 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b568c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B568C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B56D0;
                } else {
                    cur_pc = 0x802B56BC;
                }
            }
            0x802B56BC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B56E0;
                } else {
                    cur_pc = 0x802B56D0;
                }
            }
            0x802B56D0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B56E0;
            }
            0x802B56E0 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B571Cu64;
                n.r[23] = 0x2710u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B571C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B5740; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B5730; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5730 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE778)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B574C;
                } else {
                    cur_pc = 0x802B5740;
                }
            }
            0x802B5740 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE77C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B574C;
            }
            0x802B574C => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE76C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE770)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x4u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5794u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802B5794 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B57B4u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B57B4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B57C4 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802B57C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b57c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B57C8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802B5800;
                } else {
                    cur_pc = 0x802B57D8;
                }
            }
            0x802B57D8 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B5800;
                } else {
                    cur_pc = 0x802B57E8;
                }
            }
            0x802B57E8 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B5800;
                } else {
                    cur_pc = 0x802B57F8;
                }
            }
            0x802B57F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = 0x4Bu64;
                if b_taken {
                    cur_pc = 0x802B5804;
                } else {
                    cur_pc = 0x802B5800;
                }
            }
            0x802B5800 => {
                cyc += 2;
                n.r[19] = 0x16u64;
                cur_pc = 0x802B5804;
            }
            0x802B5804 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B5814 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x6Eu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x4u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC23)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B587C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B5874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5874 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2328u64;
                if b_taken {
                    cur_pc = 0x802B5880;
                } else {
                    cur_pc = 0x802B587C;
                }
            }
            0x802B587C => {
                cyc += 2;
                n.r[2] = 0x7D0u64;
                cur_pc = 0x802B5880;
            }
            0x802B5880 => {
                cyc += 7;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE784)) as i32 as i64 as u64;
                n.w16(n.r[3] as u32, n.r[2] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B589C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B58B8u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802B58B8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B58C8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE6C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B58E4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802B58E4 => {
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

pub fn f_802b5900(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5900 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B5980u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802B5980 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B598Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b598c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B598C => {
                cyc += 33;
                n.r[9] = 0x168u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE98u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x168u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE98u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x17Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE84u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x17Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE84u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802B5A0C;
            }
            0x802B5A0C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5A2Cu64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5a2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5A2C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B5A68u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B5A68 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5A7Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B5A7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5A90u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B5A90 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5AA4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B5AA4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5ABCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B5ABC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5AD0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5ad0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5AD0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B5AE4u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B5AE4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5AF4u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B5AF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5B08u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B5B08 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B5B1Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5b1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5B1C => {
                cyc += 31;
                n.r[9] = 0xFFFFFFFFFFFFFF88u64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x64u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x64u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xDCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B5B98u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802A6F00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5b98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5B98 => {
                cyc += 27;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x14A0), 0u64 as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB5E)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB5F)) as i32 as i64 as u64;
                n.r[10] = 0x32u64;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB50)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB54)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x5u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5C04u64;
                n.r[11] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B5C04 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x5u64;
                n.r[5] = 0x64u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802B5C1Cu64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B5C1C => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5C2Cu64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B6294; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5c2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5C2C => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5C64u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B5C64 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0x45800000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x43B40000u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[9] = n.fpu_mfc1(0);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B5CAC;
                } else {
                    cur_pc = 0x802B5CA8;
                }
            }
            0x802B5CA8 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802B5CAC;
            }
            0x802B5CAC => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x14A4), n.r[8] as u16);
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5cd8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5CD8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B5D00u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B5D00 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B5D14u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B5D14 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B5D28u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B5D28 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B5D3Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B5D3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B5D50u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B5D50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B5D64u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B5D64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B5D78u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5d78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5D78 => {
                cyc += 8;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B5D98u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B5D98 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B5DACu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B5DAC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B5DC0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B5DC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B5DD4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B5DD4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B5DE8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B5DE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B5DFCu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B5DFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B5E10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B5E10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B5E24u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5e24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5E24 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B5E38u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B5E38 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B5E4Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B5E4C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5E5Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B5E5C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5E6Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B5E6C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5E7Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B5E7C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5E8Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B5E8C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5E9Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B5E9C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5EACu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B5EAC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5EBCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B5EBC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5ECCu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5ecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5ECC => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x12Cu64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802B5EF4u64;
                n.r[5] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802B5EF4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B5F04 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802B5F4C;
                } else {
                    cur_pc = 0x802B5F28;
                }
            }
            0x802B5F28 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B5F4C;
                } else {
                    cur_pc = 0x802B5F38;
                }
            }
            0x802B5F38 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B5F4C;
                } else {
                    cur_pc = 0x802B5F48;
                }
            }
            0x802B5F48 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B5F4C;
            }
            0x802B5F4C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5f60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5F60 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x14B8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x14B4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B5F90u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B5F90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B5F98u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B5F98 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B5FAC => {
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
                n.cycles = cyc; n.pc = 0x802B5FDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b5fdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B5FDC => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B602C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

