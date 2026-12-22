// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802BD00C {
            if v_pc < 0x802BC888 {
                if v_pc < 0x802BC468 {
                    if v_pc < 0x802BC1F8 {
                        if v_pc >= 0x802BC028 && v_pc <= 0x802BC0B8 { f_802bc028(n); }
                        else                         if v_pc >= 0x802BC0C0 && v_pc <= 0x802BC164 { f_802bc0c0(n); }
                        else                         if v_pc >= 0x802BC174 && v_pc <= 0x802BC1EC { f_802bc174(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BC1F8 && v_pc <= 0x802BC1FC { f_802bc1f8(n); }
                        else                         if v_pc >= 0x802BC278 && v_pc <= 0x802BC310 { f_802bc278(n); }
                        else                         if v_pc >= 0x802BC318 && v_pc <= 0x802BC3B4 { f_802bc318(n); }
                        else                         if v_pc >= 0x802BC3BC && v_pc <= 0x802BC424 { f_802bc3bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BC638 {
                        if v_pc >= 0x802BC468 && v_pc <= 0x802BC4E0 { f_802bc468(n); }
                        else                         if v_pc >= 0x802BC500 && v_pc <= 0x802BC564 { f_802bc500(n); }
                        else                         if v_pc >= 0x802BC578 && v_pc <= 0x802BC620 { f_802bc578(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BC638 && v_pc <= 0x802BC6D0 { f_802bc638(n); }
                        else                         if v_pc >= 0x802BC6DC && v_pc <= 0x802BC778 { f_802bc6dc(n); }
                        else                         if v_pc >= 0x802BC77C && v_pc <= 0x802BC80C { f_802bc77c(n); }
                        else                         if v_pc >= 0x802BC818 && v_pc <= 0x802BC874 { f_802bc818(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BCC48 {
                    if v_pc < 0x802BCA2C {
                        if v_pc >= 0x802BC888 && v_pc <= 0x802BC918 { f_802bc888(n); }
                        else                         if v_pc >= 0x802BC920 && v_pc <= 0x802BC9A0 { f_802bc920(n); }
                        else                         if v_pc >= 0x802BC9A4 && v_pc <= 0x802BCA24 { f_802bc9a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BCA2C && v_pc <= 0x802BCABC { f_802bca2c(n); }
                        else                         if v_pc >= 0x802BCAC8 && v_pc <= 0x802BCB40 { f_802bcac8(n); }
                        else                         if v_pc >= 0x802BCB48 && v_pc <= 0x802BCB98 { f_802bcb48(n); }
                        else                         if v_pc >= 0x802BCB9C && v_pc <= 0x802BCC10 { f_802bcb9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BCE14 {
                        if v_pc >= 0x802BCC48 && v_pc <= 0x802BCCEC { f_802bcc48(n); }
                        else                         if v_pc >= 0x802BCCF4 && v_pc <= 0x802BCD68 { f_802bccf4(n); }
                        else                         if v_pc >= 0x802BCD80 && v_pc <= 0x802BCE0C { f_802bcd80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BCE14 && v_pc <= 0x802BCEB0 { f_802bce14(n); }
                        else                         if v_pc >= 0x802BCEB8 && v_pc <= 0x802BCF24 { f_802bceb8(n); }
                        else                         if v_pc >= 0x802BCF30 && v_pc <= 0x802BCFA8 { f_802bcf30(n); }
                        else                         if v_pc >= 0x802BCFAC && v_pc <= 0x802BD004 { f_802bcfac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802BD85C {
                if v_pc < 0x802BD424 {
                    if v_pc < 0x802BD1F8 {
                        if v_pc >= 0x802BD00C && v_pc <= 0x802BD0A0 { f_802bd00c(n); }
                        else                         if v_pc >= 0x802BD0B0 && v_pc <= 0x802BD144 { f_802bd0b0(n); }
                        else                         if v_pc >= 0x802BD150 && v_pc <= 0x802BD1C0 { f_802bd150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BD1F8 && v_pc <= 0x802BD27C { f_802bd1f8(n); }
                        else                         if v_pc >= 0x802BD29C && v_pc <= 0x802BD2EC { f_802bd29c(n); }
                        else                         if v_pc >= 0x802BD2FC && v_pc <= 0x802BD37C { f_802bd2fc(n); }
                        else                         if v_pc >= 0x802BD3A4 && v_pc <= 0x802BD3F0 { f_802bd3a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BD608 {
                        if v_pc >= 0x802BD424 && v_pc <= 0x802BD480 { f_802bd424(n); }
                        else                         if v_pc >= 0x802BD4C8 && v_pc <= 0x802BD568 { f_802bd4c8(n); }
                        else                         if v_pc >= 0x802BD570 && v_pc <= 0x802BD5F8 { f_802bd570(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BD608 && v_pc <= 0x802BD684 { f_802bd608(n); }
                        else                         if v_pc >= 0x802BD6B8 && v_pc <= 0x802BD720 { f_802bd6b8(n); }
                        else                         if v_pc >= 0x802BD744 && v_pc <= 0x802BD7AC { f_802bd744(n); }
                        else                         if v_pc >= 0x802BD7D8 && v_pc <= 0x802BD80C { f_802bd7d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BDBF4 {
                    if v_pc < 0x802BD9EC {
                        if v_pc >= 0x802BD85C && v_pc <= 0x802BD8AC { f_802bd85c(n); }
                        else                         if v_pc >= 0x802BD8C8 && v_pc <= 0x802BD940 { f_802bd8c8(n); }
                        else                         if v_pc >= 0x802BD944 && v_pc <= 0x802BD9D8 { f_802bd944(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BD9EC && v_pc <= 0x802BDA34 { f_802bd9ec(n); }
                        else                         if v_pc >= 0x802BDA3C && v_pc <= 0x802BDABC { f_802bda3c(n); }
                        else                         if v_pc >= 0x802BDAC4 && v_pc <= 0x802BDB54 { f_802bdac4(n); }
                        else                         if v_pc >= 0x802BDB5C && v_pc <= 0x802BDBEC { f_802bdb5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BDE2C {
                        if v_pc >= 0x802BDBF4 && v_pc <= 0x802BDBF4 { f_802bdbf4(n); }
                        else                         if v_pc >= 0x802BDC74 && v_pc <= 0x802BDC74 { f_802bdc74(n); }
                        else                         if v_pc >= 0x802BDCF4 && v_pc <= 0x802BDD74 { f_802bdcf4(n); }
                        else                         if v_pc >= 0x802BDD80 && v_pc <= 0x802BDE24 { f_802bdd80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BDE2C && v_pc <= 0x802BDEBC { f_802bde2c(n); }
                        else                         if v_pc >= 0x802BDEC8 && v_pc <= 0x802BDF48 { f_802bdec8(n); }
                        else                         if v_pc >= 0x802BDF78 && v_pc <= 0x802BDFD8 { f_802bdf78(n); }
                        else                         if v_pc >= 0x802BDFE0 && v_pc <= 0x802BDFE0 { f_802bdfe0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802BC028 || nxt > 0x802BDFE0 { return; }
    }
}

pub fn f_802bc028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC028 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x168), n.r[8] as u32);
                cur_pc = 0x802BC02C;
            }
            0x802BC02C => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[30] = 0xA0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802BC060u64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802BC060 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BC0A4;
                } else {
                    cur_pc = 0x802BC088;
                }
            }
            0x802BC088 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802BC09Cu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BC09C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BC0B8;
                } else {
                    cur_pc = 0x802BC0A4;
                }
            }
            0x802BC0A4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802BC0B8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BC0B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC0C0u64;
                n.cycles = cyc; n.pc = 0x802BC3D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc0c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC0C0 => {
                cyc += 13;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x140)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x140), n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x13C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13C), n.r[2] as u32);
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    cur_pc = 0x802BC0F4;
                }
            }
            0x802BC0F4 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5E00)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BC138u64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802BC138 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC140u64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802BC140 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC148u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802BC148 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802BC164u64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802BC164 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC174; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc174(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC174 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC17Cu64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802BCD80; return;
            }
            0x802BC17C => {
                cyc += 3;
                n.r[4] = n.r[3];
                n.r[31] = 0xFFFFFFFF802BC188u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802BCD80; return;
            }
            0x802BC188 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC1C8;
                } else {
                    cur_pc = 0x802BC190;
                }
            }
            0x802BC190 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC1A0;
                } else {
                    cur_pc = 0x802BC198;
                }
            }
            0x802BC198 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    cur_pc = 0x802BC1A0;
                }
            }
            0x802BC1A0 => {
                cyc += 7;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x13C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x140), 0u32);
                n.r[1] = if (n.r[2] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1F8; return;
                } else {
                    cur_pc = 0x802BC1BC;
                }
            }
            0x802BC1BC => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFFFFFFFFD8u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    cur_pc = 0x802BC1C8;
                }
            }
            0x802BC1C8 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    cur_pc = 0x802BC1D0;
                }
            }
            0x802BC1D0 => {
                cyc += 7;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x140)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13C), 0u32);
                n.r[1] = if (n.r[2] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1F8; return;
                } else {
                    cur_pc = 0x802BC1EC;
                }
            }
            0x802BC1EC => {
                cyc += 3;
                n.r[2] = 0x28u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC1FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC1F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC1F8 => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                cur_pc = 0x802BC1FC;
            }
            0x802BC1FC => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802BC278u64;
                n.r[5] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC278 => {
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
            0x802BC2C8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFEC9)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[2] as u32) as u64;
                cur_pc = 0x802BC2DC;
            }
            0x802BC2DC => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC2F4;
                } else {
                    cur_pc = 0x802BC2E8;
                }
            }
            0x802BC2E8 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC398; return;
                } else {
                    cur_pc = 0x802BC2F4;
                }
            }
            0x802BC2F4 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC318; return;
                } else {
                    cur_pc = 0x802BC300;
                }
            }
            0x802BC300 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC398; return;
                } else {
                    cur_pc = 0x802BC310;
                }
            }
            0x802BC310 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC328; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC318 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC23)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC398;
                } else {
                    cur_pc = 0x802BC328;
                }
            }
            0x802BC328 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[9] = 0x9C40u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x7u64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BC350u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802BC350 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[9] = 0x9C40u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x7u64;
                n.r[12] = 0x3u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BC378u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802BC378 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x29u64;
                n.r[31] = 0xFFFFFFFF802BC38Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802BC38C => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x137), n.r[3] as u8);
                cur_pc = 0x802BC398;
            }
            0x802BC398 => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[21] = ((n.r[21] as i32) >> 4) as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BC3AC;
                } else {
                    cur_pc = 0x802BC3A8;
                }
            }
            0x802BC3A8 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BC3AC;
            }
            0x802BC3AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC3B4u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802BC3B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC3BCu64;
                n.r[5] = 0x21u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc3bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC3BC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BC3D0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BC414;
                } else {
                    cur_pc = 0x802BC400;
                }
            }
            0x802BC400 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BC424;
                } else {
                    cur_pc = 0x802BC414;
                }
            }
            0x802BC414 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BC424;
            }
            0x802BC424 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802BC468u64;
                n.r[23] = 0x3A98u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc468(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC468 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC48C;
                } else {
                    cur_pc = 0x802BC47C;
                }
            }
            0x802BC47C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BC498;
                } else {
                    cur_pc = 0x802BC48C;
                }
            }
            0x802BC48C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BC498;
            }
            0x802BC498 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x7u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BC4E0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802BC4E0 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BC500u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc500(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC500 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BC51Cu64;
                n.r[11] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802AABE4; return;
            }
            0x802BC51C => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0x7u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BC55Cu64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D040; return;
            }
            0x802BC55C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC564u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029DC14; return;
            }
            0x802BC564 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x135), n.r[3] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC578 => {
                cyc += 23;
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
                n.r[3] = 0x3Cu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x4u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BC5E0 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7805)) as u64;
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
                let b_taken = n.r[2] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC620;
                }
            }
            0x802BC620 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x43DB)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7805), 0u64 as u8);
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC648; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC638; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC638 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC678;
                } else {
                    cur_pc = 0x802BC648;
                }
            }
            0x802BC648 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7806)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC658;
                }
            }
            0x802BC658 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC660u64;
                n.cycles = cyc; n.pc = 0x802BC7DC; return;
            }
            0x802BC660 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC668;
                }
            }
            0x802BC668 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC670u64;
                n.cycles = cyc; n.pc = 0x802BC714; return;
            }
            0x802BC670 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC678;
                }
            }
            0x802BC678 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x43DA)) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x43DB)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[3] as u8);
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC6A0;
                }
            }
            0x802BC6A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x4A90));
                n.r[1] = 0x40u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BC6D0;
                } else {
                    cur_pc = 0x802BC6B4;
                }
            }
            0x802BC6B4 => {
                cyc += 7;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49E8), n.r[5] as u8);
                n.r[5] = 0x8u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[1] as u32).wrapping_add(0x4A98), n.r[5]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC6DC; return;
                } else {
                    cur_pc = 0x802BC6D0;
                }
            }
            0x802BC6D0 => {
                cyc += 3;
                n.r[5] = n.r[4];
                n.r[31] = 0xFFFFFFFF802BC6DCu64;
                n.r[4] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc6dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC6DC => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802BC714 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[22]);
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[13]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x6480)) as i32 as i64 as u64;
                n.r[22] = 0x1u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                cur_pc = 0x802BC748;
            }
            0x802BC748 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x15)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC7B4; return;
                } else {
                    cur_pc = 0x802BC758;
                }
            }
            0x802BC758 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC7AC; return;
                } else {
                    cur_pc = 0x802BC768;
                }
            }
            0x802BC768 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[16] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC7AC; return;
                } else {
                    cur_pc = 0x802BC778;
                }
            }
            0x802BC778 => {
                cyc += 2;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BC77C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC77C => {
                cyc += 4;
                n.r[12] = n.r8(n.r[11] as u32) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BC7AC;
                } else {
                    cur_pc = 0x802BC78C;
                }
            }
            0x802BC78C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BC794u64;
                n.cycles = cyc; n.pc = 0x8029D210; return;
            }
            0x802BC794 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802BC7A4;
                } else {
                    cur_pc = 0x802BC79C;
                }
            }
            0x802BC79C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BC77C; return; }
                    cur_pc = 0x802BC77C;
                } else {
                    cur_pc = 0x802BC7A4;
                }
            }
            0x802BC7A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[22] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802BC7B4;
                } else {
                    cur_pc = 0x802BC7AC;
                }
            }
            0x802BC7AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC748; return;
                } else {
                    cur_pc = 0x802BC7B4;
                }
            }
            0x802BC7B4 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r[22];
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BC7DC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = 0x0u64;
                cur_pc = 0x802BC804;
            }
            0x802BC804 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC824; return;
                } else {
                    cur_pc = 0x802BC80C;
                }
            }
            0x802BC80C => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC828; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC818; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc818(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC818 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC804; return;
                } else {
                    cur_pc = 0x802BC824;
                }
            }
            0x802BC824 => {
                cyc += 2;
                n.r[12] = 0x1u64;
                cur_pc = 0x802BC828;
            }
            0x802BC828 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BC840 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.r[3] = 0x28u64;
                cur_pc = 0x802BC85C;
            }
            0x802BC85C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC874;
                } else {
                    cur_pc = 0x802BC864;
                }
            }
            0x802BC864 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x7), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BC85C; return; }
                    cur_pc = 0x802BC85C;
                } else {
                    cur_pc = 0x802BC874;
                }
            }
            0x802BC874 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc888(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC888 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802BC908;
            }
            0x802BC908 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802BC90C;
            }
            0x802BC90C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.r[3] = 0x28u64;
                cur_pc = 0x802BC918;
            }
            0x802BC918 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC958; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BC920; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC920 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BC918; return;
                } else {
                    cur_pc = 0x802BC930;
                }
            }
            0x802BC930 => {
                cyc += 3;
                n.r[4] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[25];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BC918; return;
                } else {
                    cur_pc = 0x802BC93C;
                }
            }
            0x802BC93C => {
                cyc += 3;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[4] != n.r[11];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BC918; return;
                } else {
                    cur_pc = 0x802BC948;
                }
            }
            0x802BC948 => {
                cyc += 4;
                n.r[4] = n.r16((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_add(0x4), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC9A4; return;
                } else {
                    cur_pc = 0x802BC958;
                }
            }
            0x802BC958 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.r[3] = 0x28u64;
                cur_pc = 0x802BC964;
            }
            0x802BC964 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC9A4; return;
                } else {
                    cur_pc = 0x802BC96C;
                }
            }
            0x802BC96C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BC984;
                } else {
                    cur_pc = 0x802BC97C;
                }
            }
            0x802BC97C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BC964; return; }
                    cur_pc = 0x802BC964;
                } else {
                    cur_pc = 0x802BC984;
                }
            }
            0x802BC984 => {
                cyc += 7;
                n.w8((n.r[2] as u32).wrapping_add(0x6), n.r[11] as u8);
                n.w16((n.r[2] as u32).wrapping_add(0x4), n.r[6] as u16);
                n.w32(n.r[2] as u32, n.r[25] as u32);
                n.r[16] = n.r[2];
                n.r[4] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BC9A0u64;
                n.r[5] = 0x14u64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802BC9A0 => {
                cyc += 2;
                n.w8((n.r[16] as u32).wrapping_add(0x7), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802BC9A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bc9a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BC9A4 => {
                cyc += 32;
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
                cur_pc = 0x802BCA20;
            }
            0x802BCA20 => {
                cyc += 2;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802BCA24;
            }
            0x802BCA24 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bca2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCA2C => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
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
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.r[3] = 0x28u64;
                cur_pc = 0x802BCA68;
            }
            0x802BCA68 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCBA4; return;
                } else {
                    cur_pc = 0x802BCA70;
                }
            }
            0x802BCA70 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB9C; return;
                } else {
                    cur_pc = 0x802BCA80;
                }
            }
            0x802BCA80 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB98; return;
                } else {
                    cur_pc = 0x802BCA8C;
                }
            }
            0x802BCA8C => {
                cyc += 10;
                n.r[6] = n.r16((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x7), 0u64 as u8);
                n.r[25] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[2] as u32).wrapping_add(0x6)) as u64;
                n.r[4] = 0xAu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[4] as u8);
                n.r[1] = if (n.r[6] as i64) < (501i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                if b_taken {
                    cur_pc = 0x802BCABC;
                } else {
                    cur_pc = 0x802BCAB4;
                }
            }
            0x802BCAB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCAC8; return;
                } else {
                    cur_pc = 0x802BCABC;
                }
            }
            0x802BCABC => {
                cyc += 4;
                n.r[4] = 0x1F4u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802BCAC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcac8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCAC8 => {
                cyc += 7;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0xEC)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BCAE8;
                } else {
                    cur_pc = 0x802BCAE4;
                }
            }
            0x802BCAE4 => {
                cyc += 2;
                n.r[13] = 0x64u64;
                cur_pc = 0x802BCAE8;
            }
            0x802BCAE8 => {
                cyc += 3;
                n.r[1] = 0x64u64;
                let b_taken = n.r[13] != n.r[1];
                n.w8((n.r[12] as u32).wrapping_add(0xEC), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB78; return;
                } else {
                    cur_pc = 0x802BCAF4;
                }
            }
            0x802BCAF4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCAFCu64;
                n.cycles = cyc; n.pc = 0x802C1438; return;
            }
            0x802BCAFC => {
                cyc += 4;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802BCB24;
                } else {
                    cur_pc = 0x802BCB0C;
                }
            }
            0x802BCB0C => {
                cyc += 4;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802BCB24;
                } else {
                    cur_pc = 0x802BCB1C;
                }
            }
            0x802BCB1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB24u64;
                n.cycles = cyc; n.pc = 0x802C09B8; return;
            }
            0x802BCB24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB2Cu64;
                n.cycles = cyc; n.pc = 0x802C0E8C; return;
            }
            0x802BCB2C => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r64((n.r[6] as u32).wrapping_add(0x4A90));
                n.r[1] = 0x200u64;
                let b_taken = n.r[6] == n.r[1];
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB50; return;
                } else {
                    cur_pc = 0x802BCB40;
                }
            }
            0x802BCB40 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BCB48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcb48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCB48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB50u64;
                n.cycles = cyc; n.pc = 0x802BF384; return;
            }
            0x802BCB50 => {
                cyc += 3;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BCB58;
            }
            0x802BCB58 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    cur_pc = 0x802BCB78;
                } else {
                    cur_pc = 0x802BCB60;
                }
            }
            0x802BCB60 => {
                cyc += 3;
                n.r[8] = n.r16((n.r[6] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[8] != n.r[11];
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCB58; return; }
                    cur_pc = 0x802BCB58;
                } else {
                    cur_pc = 0x802BCB6C;
                }
            }
            0x802BCB6C => {
                cyc += 3;
                n.w8((n.r[6] as u32).wrapping_add(0x51), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCB58; return; }
                    cur_pc = 0x802BCB58;
                } else {
                    cur_pc = 0x802BCB78;
                }
            }
            0x802BCB78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB80u64;
                n.cycles = cyc; n.pc = 0x802BF668; return;
            }
            0x802BCB80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB88u64;
                n.cycles = cyc; n.pc = 0x802BF534; return;
            }
            0x802BCB88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCB90u64;
                n.cycles = cyc; n.pc = 0x802BF898; return;
            }
            0x802BCB90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCB9C; return;
                } else {
                    cur_pc = 0x802BCB98;
                }
            }
            0x802BCB98 => {
                cyc += 2;
                n.w8((n.r[2] as u32).wrapping_add(0x7), n.r[4] as u8);
                n.cycles = cyc; n.pc = 0x802BCB9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcb9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCB9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCA68; return;
                } else {
                    cur_pc = 0x802BCBA4;
                }
            }
            0x802BCBA4 => {
                cyc += 13;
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
            0x802BCBD8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x77D8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x77D4)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[2] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BCC10 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x77E8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x77E4)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[2] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcc48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCC48 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8060)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x77E8)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BCCAC;
                } else {
                    cur_pc = 0x802BCC7C;
                }
            }
            0x802BCC7C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x77D4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x77D8)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BCC90;
            }
            0x802BCC90 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802BCCAC;
                } else {
                    cur_pc = 0x802BCC98;
                }
            }
            0x802BCC98 => {
                cyc += 5;
                n.r[5] = n.r8(n.r[3] as u32) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x1), n.r[5] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCC90; return; }
                    cur_pc = 0x802BCC90;
                } else {
                    cur_pc = 0x802BCCAC;
                }
            }
            0x802BCCAC => {
                cyc += 10;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x77E4)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[2] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BCCD4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[31] = 0xFFFFFFFF802BCCECu64;
                n.r[2] = n.r[30];
                n.cycles = cyc; n.pc = 0x802BCD80; return;
            }
            0x802BCCEC => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCD0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BCCF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bccf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCCF4 => {
                cyc += 7;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x77D4)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.w8(n.r[3] as u32, n.r[30] as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                cur_pc = 0x802BCD0C;
            }
            0x802BCD0C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BCD20 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D4)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x77D8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BCD4C;
            }
            0x802BCD4C => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    cur_pc = 0x802BCD68;
                } else {
                    cur_pc = 0x802BCD54;
                }
            }
            0x802BCD54 => {
                cyc += 4;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[6];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCD4C; return; }
                    cur_pc = 0x802BCD4C;
                } else {
                    cur_pc = 0x802BCD64;
                }
            }
            0x802BCD64 => {
                cyc += 2;
                n.r[3] = 0x1u64;
                cur_pc = 0x802BCD68;
            }
            0x802BCD68 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcd80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCD80 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D4)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x77D8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BCDAC;
            }
            0x802BCDAC => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    cur_pc = 0x802BCDC8;
                } else {
                    cur_pc = 0x802BCDB4;
                }
            }
            0x802BCDB4 => {
                cyc += 4;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[6];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCDAC; return; }
                    cur_pc = 0x802BCDAC;
                } else {
                    cur_pc = 0x802BCDC4;
                }
            }
            0x802BCDC4 => {
                cyc += 2;
                n.r[3] = 0x1u64;
                cur_pc = 0x802BCDC8;
            }
            0x802BCDC8 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BCDE0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77E4)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x77E8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BCE0C;
            }
            0x802BCE0C => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCE28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BCE14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bce14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCE14 => {
                cyc += 4;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[30] != n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCE0C; return;
                } else {
                    cur_pc = 0x802BCE24;
                }
            }
            0x802BCE24 => {
                cyc += 2;
                n.r[3] = 0x1u64;
                cur_pc = 0x802BCE28;
            }
            0x802BCE28 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BCE40 => {
                cyc += 29;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[18] = 0x980000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[18] = n.r[18] | 0x967Fu64;
                n.r[19] = 0x0u64;
                n.r[22] = 0x0u64;
                cur_pc = 0x802BCEB0;
            }
            0x802BCEB0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCF0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BCEB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bceb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCEB8 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BCEB0; return;
                } else {
                    cur_pc = 0x802BCEC4;
                }
            }
            0x802BCEC4 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEA)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BCEB0; return;
                } else {
                    cur_pc = 0x802BCED0;
                }
            }
            0x802BCED0 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BCEE0u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BCEE0 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCEB0; return;
                } else {
                    cur_pc = 0x802BCEEC;
                }
            }
            0x802BCEEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCEF4u64;
                n.cycles = cyc; n.pc = 0x802BD064; return;
            }
            0x802BCEF4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCEB0; return;
                } else {
                    cur_pc = 0x802BCEFC;
                }
            }
            0x802BCEFC => {
                cyc += 4;
                n.r[18] = n.r[17];
                n.r[19] = ((n.r[8] as u32).wrapping_add(0xFFFFFF04)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[22] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCEB0; return;
                } else {
                    cur_pc = 0x802BCF0C;
                }
            }
            0x802BCF0C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x36C0)) as u64;
                cur_pc = 0x802BCF1C;
            }
            0x802BCF1C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCF64; return;
                } else {
                    cur_pc = 0x802BCF24;
                }
            }
            0x802BCF24 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCF58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BCF30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcf30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCF30 => {
                cyc += 4;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BCF40u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BCF40 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BCF58;
                } else {
                    cur_pc = 0x802BCF4C;
                }
            }
            0x802BCF4C => {
                cyc += 4;
                n.r[22] = 0x2u64;
                n.r[19] = n.r[8];
                n.r[18] = n.r[17];
                cur_pc = 0x802BCF58;
            }
            0x802BCF58 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCF1C; return;
                } else {
                    cur_pc = 0x802BCF64;
                }
            }
            0x802BCF64 => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x6480)) as i32 as i64 as u64;
                cur_pc = 0x802BCF6C;
            }
            0x802BCF6C => {
                cyc += 4;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x15)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCFE8; return;
                } else {
                    cur_pc = 0x802BCF7C;
                }
            }
            0x802BCF7C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCFE0; return;
                } else {
                    cur_pc = 0x802BCF8C;
                }
            }
            0x802BCF8C => {
                cyc += 4;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BCF9Cu64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BCF9C => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCFE0; return;
                } else {
                    cur_pc = 0x802BCFA8;
                }
            }
            0x802BCFA8 => {
                cyc += 2;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BCFAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bcfac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BCFAC => {
                cyc += 4;
                n.r[12] = n.r8(n.r[11] as u32) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BCFE0;
                } else {
                    cur_pc = 0x802BCFBC;
                }
            }
            0x802BCFBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BCFC4u64;
                n.cycles = cyc; n.pc = 0x8029D210; return;
            }
            0x802BCFC4 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802BCFD4;
                } else {
                    cur_pc = 0x802BCFCC;
                }
            }
            0x802BCFCC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BCFAC; return; }
                    cur_pc = 0x802BCFAC;
                } else {
                    cur_pc = 0x802BCFD4;
                }
            }
            0x802BCFD4 => {
                cyc += 4;
                n.r[22] = 0x3u64;
                n.r[19] = n.r[8];
                n.r[18] = n.r[17];
                cur_pc = 0x802BCFE0;
            }
            0x802BCFE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BCF6C; return;
                } else {
                    cur_pc = 0x802BCFE8;
                }
            }
            0x802BCFE8 => {
                cyc += 2;
                let b_taken = n.r[22] == 0u64;
                n.r[20] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD020; return;
                } else {
                    cur_pc = 0x802BCFF0;
                }
            }
            0x802BCFF0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD014; return;
                } else {
                    cur_pc = 0x802BCFFC;
                }
            }
            0x802BCFFC => {
                cyc += 2;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD00C; return;
                } else {
                    cur_pc = 0x802BD004;
                }
            }
            0x802BD004 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[19] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD020; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD00C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd00c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD00C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[19] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD020;
                } else {
                    cur_pc = 0x802BD014;
                }
            }
            0x802BD014 => {
                cyc += 4;
                n.r[21] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[21] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BD020;
            }
            0x802BD020 => {
                cyc += 17;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC790)) as i32 as i64 as u64;
                n.w32(n.r[21] as u32, n.r[20] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7808), n.r[22] as u8);
                n.r[2] = n.r[19];
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BD064 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x18F8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFF04)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD0F0; return;
                } else {
                    cur_pc = 0x802BD090;
                }
            }
            0x802BD090 => {
                cyc += 3;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802BD098;
            }
            0x802BD098 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD0F0; return;
                } else {
                    cur_pc = 0x802BD0A0;
                }
            }
            0x802BD0A0 => {
                cyc += 4;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[12] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD0B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD0B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD0B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD098; return;
                } else {
                    cur_pc = 0x802BD0B8;
                }
            }
            0x802BD0B8 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD0C0;
            }
            0x802BD0C0 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802BD0EC;
                } else {
                    cur_pc = 0x802BD0C8;
                }
            }
            0x802BD0C8 => {
                cyc += 7;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xEC)) as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BD0F0;
                } else {
                    cur_pc = 0x802BD0E4;
                }
            }
            0x802BD0E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD0C0; return; }
                    cur_pc = 0x802BD0C0;
                } else {
                    cur_pc = 0x802BD0EC;
                }
            }
            0x802BD0EC => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802BD0F0;
            }
            0x802BD0F0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BD10C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7809)) as u64;
                n.r[1] = 0x2u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                let b_taken = n.r[11] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD168; return;
                } else {
                    cur_pc = 0x802BD144;
                }
            }
            0x802BD144 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD15C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD150; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD150 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD170;
                } else {
                    cur_pc = 0x802BD15C;
                }
            }
            0x802BD15C => {
                cyc += 3;
                n.r[11] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD170;
                } else {
                    cur_pc = 0x802BD168;
                }
            }
            0x802BD168 => {
                cyc += 3;
                n.r[11] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD170;
            }
            0x802BD170 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BD194u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BD194 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6FC)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[11] as u32) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802BD1C0;
                } else {
                    cur_pc = 0x802BD1A8;
                }
            }
            0x802BD1A8 => {
                cyc += 5;
                n.divu(n.r[17] as u32, n.r[11] as u32);
                n.r[17] = n.lo;
                n.r[17] = n.lo;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802BD1C0;
                } else {
                    cur_pc = 0x802BD1BC;
                }
            }
            0x802BD1BC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BD1BC); return;
            }
            0x802BD1C0 => {
                cyc += 14;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC7C8)) as i32 as i64 as u64;
                n.w32(n.r[21] as u32, n.r[17] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD1F8 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w32((n.r[1] as u32).wrapping_add(0x7658), n.r[8] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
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
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BD248u64;
                n.w32((n.r[1] as u32).wrapping_add(0x765C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802C08C4; return;
            }
            0x802BD248 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD250u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0CBC; return;
            }
            0x802BD250 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[8] = n.r[7];
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BD274;
                } else {
                    cur_pc = 0x802BD268;
                }
            }
            0x802BD268 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x24D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD27C;
                } else {
                    cur_pc = 0x802BD274;
                }
            }
            0x802BD274 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2ED0)) as i32 as i64 as u64;
                cur_pc = 0x802BD27C;
            }
            0x802BD27C => {
                cyc += 9;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3964)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[2] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD29C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd29c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD29C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD804; return;
                } else {
                    cur_pc = 0x802BD2A4;
                }
            }
            0x802BD2A4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[7] = n.r8((n.r[2] as u32).wrapping_add(0xE8)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802BD2B0;
            }
            0x802BD2B0 => {
                cyc += 5;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD7AC; return;
                } else {
                    cur_pc = 0x802BD2C4;
                }
            }
            0x802BD2C4 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD2B0; return; }
                    cur_pc = 0x802BD2B0;
                } else {
                    cur_pc = 0x802BD2CC;
                }
            }
            0x802BD2CC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[2] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BD2EC;
                } else {
                    cur_pc = 0x802BD2DC;
                }
            }
            0x802BD2DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD2E4u64;
                n.cycles = cyc; n.pc = 0x802BD8C8; return;
            }
            0x802BD2E4 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD7AC; return;
                } else {
                    cur_pc = 0x802BD2EC;
                }
            }
            0x802BD2EC => {
                cyc += 4;
                n.r[11] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD4C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD2FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd2fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD2FC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF78)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x765C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x802BD37C;
            }
            0x802BD37C => {
                cyc += 10;
                n.r[6] = n.r32((n.r[2] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[7] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x765C), n.r[7] as u32);
                n.r[7] = ((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.r[7] = n.r32((n.r[2] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802BD3A4u64;
                n.r[7] = n.r[11];
                n.cycles = cyc; n.pc = 0x802933A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd3a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD3A4 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                cur_pc = 0x802BD3F0;
            }
            0x802BD3F0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF78)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x7664)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.cycles = cyc; n.pc = 0x802BD424; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd424(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD424 => {
                cyc += 20;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x7668)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[2] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x766C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BD470;
            }
            0x802BD470 => {
                cyc += 4;
                n.w32((n.r[2] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BD480u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD99C; return;
            }
            0x802BD480 => {
                cyc += 19;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD4C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd4c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD4C8 => {
                cyc += 10;
                n.r[11] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BD4F0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BDDB4; return;
            }
            0x802BD4F0 => {
                cyc += 31;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x9u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.r[14] = 0xFFFFFFFF80000000u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x9u64;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[15] = ((n.r[6] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[1] = 0x6000000u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[15] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BD568;
            }
            0x802BD568 => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD58C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD570; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd570(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD570 => {
                cyc += 7;
                n.r[16] = n.r64(n.r[7] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w64((n.r[6] as u32).wrapping_sub(0x8), n.r[16]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[8] as u32).wrapping_sub(0x8), n.r[16]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD568; return;
                } else {
                    cur_pc = 0x802BD58C;
                }
            }
            0x802BD58C => {
                cyc += 2;
                n.r[14] = 0x1u64;
                cur_pc = 0x802BD590;
            }
            0x802BD590 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD7AC; return;
                } else {
                    cur_pc = 0x802BD598;
                }
            }
            0x802BD598 => {
                cyc += 5;
                n.r[7] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802BD5A8;
            }
            0x802BD5A8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD608; return;
                } else {
                    cur_pc = 0x802BD5B0;
                }
            }
            0x802BD5B0 => {
                cyc += 10;
                n.r[16] = n.r16(n.r[12] as u32) as u64;
                n.r[17] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[19] = ((n.r[2] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[18] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[19] = n.r8(n.r[19] as u32) as u64;
                if b_taken {
                    cur_pc = 0x802BD5EC;
                } else {
                    cur_pc = 0x802BD5D8;
                }
            }
            0x802BD5D8 => {
                cyc += 3;
                n.r[1] = if (n.r[19] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD5A8; return; }
                    cur_pc = 0x802BD5A8;
                } else {
                    cur_pc = 0x802BD5E4;
                }
            }
            0x802BD5E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BD5F8;
                } else {
                    cur_pc = 0x802BD5EC;
                }
            }
            0x802BD5EC => {
                cyc += 3;
                n.r[1] = if (n.r[18] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD5A8; return; }
                    cur_pc = 0x802BD5A8;
                } else {
                    cur_pc = 0x802BD5F8;
                }
            }
            0x802BD5F8 => {
                cyc += 4;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD7A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD608; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD608 => {
                cyc += 6;
                n.r[19] = ((n.r[2] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 1) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[20] = n.r16(n.r[19] as u32) as u64;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD6D8; return;
                } else {
                    cur_pc = 0x802BD620;
                }
            }
            0x802BD620 => {
                cyc += 22;
                n.r[21] = ((n.r[2] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[22] = n.r16(n.r[21] as u32) as u64;
                n.r[23] = 0xFFFFFFFFFFFF8AD0u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[22] as u32, n.r[22] as u32);
                n.w16(n.r[21] as u32, n.r[22] as u16);
                n.r[22] = n.lo;
                n.multu(n.r[22] as u32, n.r[23] as u32);
                n.r[23] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[23] = n.r16(n.r[23] as u32) as u64;
                n.r[22] = n.lo;
                n.r[23] = ((n.r[23] as u32) << 16) as i32 as i64 as u64;
                n.r[23] = (0u32.wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[23] as i64) < (n.r[22] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD6BC; return;
                } else {
                    cur_pc = 0x802BD678;
                }
            }
            0x802BD678 => {
                cyc += 3;
                n.w16(n.r[19] as u32, 0u64 as u16);
                n.r[31] = 0xFFFFFFFF802BD684u64;
                n.r[7] = ((n.r[7] as u32) >> 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BFD1C; return;
            }
            0x802BD684 => {
                cyc += 13;
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE4)) as i32 as i64 as u64;
                n.r[23] = 0xAu64;
                n.w8(n.r[28] as u32, n.r[23] as u8);
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE8)) as i32 as i64 as u64;
                n.r[23] = 0x12Cu64;
                n.w32(n.r[28] as u32, n.r[23] as u32);
                n.r[28] = ((n.r[7] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[23] = 0x64u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BD6B8u64;
                n.w8(n.r[28] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802BD85C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD6B8 => {
                cyc += 2;
                n.r[7] = ((n.r[7] as u32) << 1) as i32 as i64 as u64;
                cur_pc = 0x802BD6BC;
            }
            0x802BD6BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD6C4u64;
                n.cycles = cyc; n.pc = 0x802BE574; return;
            }
            0x802BD6C4 => {
                cyc += 6;
                n.r[1] = 0x1040000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[21] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD6D8;
            }
            0x802BD6D8 => {
                cyc += 5;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD6FC;
                } else {
                    cur_pc = 0x802BD6EC;
                }
            }
            0x802BD6EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD6F4u64;
                n.cycles = cyc; n.pc = 0x802BE228; return;
            }
            0x802BD6F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BD718;
                } else {
                    cur_pc = 0x802BD6FC;
                }
            }
            0x802BD6FC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    cur_pc = 0x802BD718;
                } else {
                    cur_pc = 0x802BD704;
                }
            }
            0x802BD704 => {
                cyc += 5;
                n.r[17] = n.r64(n.r[15] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[6] as u32).wrapping_sub(0x8), n.r[17]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD6FC; return; }
                    cur_pc = 0x802BD6FC;
                } else {
                    cur_pc = 0x802BD718;
                }
            }
            0x802BD718 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD744; return;
                } else {
                    cur_pc = 0x802BD720;
                }
            }
            0x802BD720 => {
                cyc += 10;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[1] = 0x1040000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[1] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[21] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD744; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd744(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD744 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD768;
                } else {
                    cur_pc = 0x802BD758;
                }
            }
            0x802BD758 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD760u64;
                n.cycles = cyc; n.pc = 0x802BE3C8; return;
            }
            0x802BD760 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BD784;
                } else {
                    cur_pc = 0x802BD768;
                }
            }
            0x802BD768 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    cur_pc = 0x802BD784;
                } else {
                    cur_pc = 0x802BD770;
                }
            }
            0x802BD770 => {
                cyc += 5;
                n.r[17] = n.r64(n.r[15] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[8] as u32).wrapping_sub(0x8), n.r[17]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD768; return; }
                    cur_pc = 0x802BD768;
                } else {
                    cur_pc = 0x802BD784;
                }
            }
            0x802BD784 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                if b_taken {
                    cur_pc = 0x802BD79C;
                } else {
                    cur_pc = 0x802BD78C;
                }
            }
            0x802BD78C => {
                cyc += 5;
                n.w32(n.r[8] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD79C;
            }
            0x802BD79C => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BD7AC;
                } else {
                    cur_pc = 0x802BD7A4;
                }
            }
            0x802BD7A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD590; return;
                } else {
                    cur_pc = 0x802BD7AC;
                }
            }
            0x802BD7AC => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.w32(n.r[8] as u32, n.r[1] as u32);
                n.r[7] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[7] as u32).wrapping_add(0xE)) as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD7FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD7D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd7d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD7D8 => {
                cyc += 10;
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD7FC;
            }
            0x802BD7FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD29C; return;
                } else {
                    cur_pc = 0x802BD804;
                }
            }
            0x802BD804 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD80Cu64;
                n.cycles = cyc; n.pc = 0x802C12E0; return;
            }
            0x802BD80C => {
                cyc += 20;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), 0u32);
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd85c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD85C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BD880;
            }
            0x802BD880 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802BD8AC;
                } else {
                    cur_pc = 0x802BD888;
                }
            }
            0x802BD888 => {
                cyc += 3;
                n.r[5] = n.r16((n.r[3] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[5] != n.r[7];
                if b_taken {
                    n.r[3] = ((n.r[3] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD880; return; }
                    cur_pc = 0x802BD880;
                } else {
                    cur_pc = 0x802BD894;
                }
            }
            0x802BD894 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.r[3] = ((n.r[3] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD880; return; }
                    cur_pc = 0x802BD880;
                } else {
                    cur_pc = 0x802BD8A0;
                }
            }
            0x802BD8A0 => {
                cyc += 3;
                n.w8((n.r[3] as u32).wrapping_add(0x51), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD880; return; }
                    cur_pc = 0x802BD880;
                } else {
                    cur_pc = 0x802BD8AC;
                }
            }
            0x802BD8AC => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd8c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD8C8 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[30]);
                n.r[1] = 0x32u64;
                cur_pc = 0x802BD924;
            }
            0x802BD924 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[1];
                n.r[9] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD944; return;
                } else {
                    cur_pc = 0x802BD930;
                }
            }
            0x802BD930 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BD938u64;
                n.cycles = cyc; n.pc = 0x80286090; return;
            }
            0x802BD938 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                n.r[9] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD944; return;
                } else {
                    cur_pc = 0x802BD940;
                }
            }
            0x802BD940 => {
                cyc += 2;
                n.r[9] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802BD944; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd944(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD944 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BD99C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = ((n.r[7] as u32) << 11) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BD9D0;
            }
            0x802BD9D0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BD9EC; return;
                } else {
                    cur_pc = 0x802BD9D8;
                }
            }
            0x802BD9D8 => {
                cyc += 5;
                n.r[4] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x2), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BD9D0; return; }
                    cur_pc = 0x802BD9D0;
                } else {
                    n.cycles = cyc; n.pc = 0x802BD9EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bd9ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BD9EC => {
                cyc += 19;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16(n.r[16] as u32, n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x2), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x4), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x6), n.r[4] as u16);
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BDA34;
            }
            0x802BDA34 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDAB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDA3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bda3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDA3C => {
                cyc += 29;
                n.r[4] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x14), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x12)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x12), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x10)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x10), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0xE)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0xE), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0xC)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0xC), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0xA)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0xA), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x8)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x8), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x4), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDA34; return;
                } else {
                    cur_pc = 0x802BDAB0;
                }
            }
            0x802BDAB0 => {
                cyc += 4;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[3] = 0x4u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BDABC;
            }
            0x802BDABC => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDAF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDAC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDAC4 => {
                cyc += 12;
                n.r[4] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x4), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x2), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDABC; return;
                } else {
                    cur_pc = 0x802BDAF4;
                }
            }
            0x802BDAF4 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BDB04;
            }
            0x802BDB04 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[3];
                if b_taken {
                    cur_pc = 0x802BDB44;
                } else {
                    cur_pc = 0x802BDB0C;
                }
            }
            0x802BDB0C => {
                cyc += 14;
                n.r[4] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x38), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x34)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x34), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x30)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x30), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x10), n.r[4] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BDB04; return; }
                    cur_pc = 0x802BDB04;
                } else {
                    cur_pc = 0x802BDB44;
                }
            }
            0x802BDB44 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BDB54;
            }
            0x802BDB54 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDB94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDB5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdb5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDB5C => {
                cyc += 14;
                n.r[4] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x38), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x34)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x34), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x30)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x30), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x10), n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDB54; return;
                } else {
                    cur_pc = 0x802BDB94;
                }
            }
            0x802BDB94 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BDBA4;
            }
            0x802BDBA4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[3];
                if b_taken {
                    cur_pc = 0x802BDBD8;
                } else {
                    cur_pc = 0x802BDBAC;
                }
            }
            0x802BDBAC => {
                cyc += 11;
                n.r[4] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x8), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[16] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[16] as u32).wrapping_sub(0x4), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BDBA4; return; }
                    cur_pc = 0x802BDBA4;
                } else {
                    cur_pc = 0x802BDBD8;
                }
            }
            0x802BDBD8 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as i32) >> 2) as i64 as u64;
                n.r[25] = ((n.r[7] as i32) >> 2) as i64 as u64;
                n.r[30] = ((n.r[8] as i32) >> 2) as i64 as u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BDBEC;
            }
            0x802BDBEC => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDDA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDBF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdbf4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDBF4 => {
                cyc += 33;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[5] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[15] as i64, n.r[19] as i64);
                n.r[8] = n.r32((n.r[12] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[5] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[4] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[3] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[3] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x30), n.r[5] as u32);
                n.r[20] = n.lo;
                n.w32((n.r[12] as u32).wrapping_add(0x34), n.r[6] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.dmult(n.r[16] as i64, n.r[18] as i64);
                n.cycles = cyc; n.pc = 0x802BDC74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdc74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDC74 => {
                cyc += 33;
                n.w32((n.r[12] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[21] = n.lo;
                n.r[20] = n.r[20].wrapping_sub(n.r[21]);
                n.fpu_dmtc1(0, n.r[20]);
                n.dmult(n.r[16] as i64, n.r[17] as i64);
                n.w64(n.r[12] as u32, n.r[20]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(2, 0, 0, 0);
                n.r[21] = n.lo;
                n.dmult(n.r[14] as i64, n.r[19] as i64);
                n.r[22] = n.lo;
                n.r[21] = n.r[21].wrapping_sub(n.r[22]);
                n.fpu_dmtc1(2, n.r[21]);
                n.dmult(n.r[14] as i64, n.r[18] as i64);
                n.w64((n.r[12] as u32).wrapping_add(0x8), n.r[21]);
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[22] = n.lo;
                n.dmult(n.r[15] as i64, n.r[17] as i64);
                n.r[23] = n.lo;
                n.r[22] = n.r[22].wrapping_sub(n.r[23]);
                n.fpu_dmtc1(2, n.r[22]);
                n.dmult(n.r[20] as i64, n.r[6] as i64);
                n.w64((n.r[12] as u32).wrapping_add(0x10), n.r[22]);
                n.cycles = cyc; n.pc = 0x802BDCF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdcf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDCF4 => {
                cyc += 18;
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[23] = n.lo;
                n.fpu_swc1(0, (n.r[12] as u32).wrapping_add(0x24));
                n.fpu_s(4, 0, 0, 0);
                n.dmult(n.r[21] as i64, n.r[7] as i64);
                n.r[24] = n.lo;
                n.r[23] = n.r[23].wrapping_add(n.r[24]);
                n.dmult(n.r[22] as i64, n.r[8] as i64);
                n.r[24] = n.lo;
                n.r[23] = n.r[23].wrapping_add(n.r[24]);
                n.r[23] = 0u64.wrapping_sub(n.r[23]);
                n.w64((n.r[12] as u32).wrapping_add(0x18), n.r[23]);
                n.fpu_swc1(0, (n.r[12] as u32).wrapping_add(0x20));
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BDD40;
                } else {
                    cur_pc = 0x802BDD3C;
                }
            }
            0x802BDD3C => {
                cyc += 2;
                n.r[20] = 0u64.wrapping_sub(n.r[20]);
                cur_pc = 0x802BDD40;
            }
            0x802BDD40 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BDD4C;
                } else {
                    cur_pc = 0x802BDD48;
                }
            }
            0x802BDD48 => {
                cyc += 2;
                n.r[21] = 0u64.wrapping_sub(n.r[21]);
                cur_pc = 0x802BDD4C;
            }
            0x802BDD4C => {
                cyc += 2;
                let b_taken = (n.r[22] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BDD58;
                } else {
                    cur_pc = 0x802BDD54;
                }
            }
            0x802BDD54 => {
                cyc += 2;
                n.r[22] = 0u64.wrapping_sub(n.r[22]);
                cur_pc = 0x802BDD58;
            }
            0x802BDD58 => {
                cyc += 3;
                n.r[1] = if (n.r[22] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[22] as i64) < (n.r[21] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802BDD74;
                } else {
                    cur_pc = 0x802BDD64;
                }
            }
            0x802BDD64 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BDD74;
                } else {
                    cur_pc = 0x802BDD6C;
                }
            }
            0x802BDD6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDD9C; return;
                } else {
                    cur_pc = 0x802BDD74;
                }
            }
            0x802BDD74 => {
                cyc += 3;
                n.r[1] = if (n.r[21] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[21] as i64) < (n.r[22] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDD94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDD80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdd80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDD80 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BDD94;
                } else {
                    cur_pc = 0x802BDD88;
                }
            }
            0x802BDD88 => {
                cyc += 3;
                n.r[21] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x802BDD9C;
                } else {
                    cur_pc = 0x802BDD94;
                }
            }
            0x802BDD94 => {
                cyc += 3;
                n.r[21] = 0x2u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), n.r[21] as u8);
                cur_pc = 0x802BDD9C;
            }
            0x802BDD9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDBEC; return;
                } else {
                    cur_pc = 0x802BDDA4;
                }
            }
            0x802BDDA4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BDDB4 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDE44; return;
                } else {
                    cur_pc = 0x802BDDF4;
                }
            }
            0x802BDDF4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802BDE14;
                } else {
                    cur_pc = 0x802BDE04;
                }
            }
            0x802BDE04 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDE44; return;
                } else {
                    cur_pc = 0x802BDE14;
                }
            }
            0x802BDE14 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7806)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1F4; return;
                } else {
                    cur_pc = 0x802BDE24;
                }
            }
            0x802BDE24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BDE2Cu64;
                n.cycles = cyc; n.pc = 0x802BC7DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bde2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDE2C => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1F4; return;
                } else {
                    cur_pc = 0x802BDE34;
                }
            }
            0x802BDE34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BDE3Cu64;
                n.cycles = cyc; n.pc = 0x802BC714; return;
            }
            0x802BDE3C => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1F4; return;
                } else {
                    cur_pc = 0x802BDE44;
                }
            }
            0x802BDE44 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1F4; return;
                } else {
                    cur_pc = 0x802BDE4C;
                }
            }
            0x802BDE4C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE178; return;
                } else {
                    cur_pc = 0x802BDE58;
                }
            }
            0x802BDE58 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE114; return;
                } else {
                    cur_pc = 0x802BDE60;
                }
            }
            0x802BDE60 => {
                cyc += 23;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) >> 11) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[15] as u32);
                n.r[14] = ((n.r[14] as u32) >> 11) as i32 as i64 as u64;
                n.r[16] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                n.fpu_mtc1(2, n.r[16] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 0);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(4, 0, 0, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDF3C; return;
                } else {
                    cur_pc = 0x802BDEBC;
                }
            }
            0x802BDEBC => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDF00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDEC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDEC8 => {
                cyc += 12;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802BDEF8u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802BDEF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDFBC; return;
                } else {
                    cur_pc = 0x802BDF00;
                }
            }
            0x802BDF00 => {
                cyc += 12;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[12] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802BDF30u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802BDF30 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDFBC; return;
                } else {
                    cur_pc = 0x802BDF3C;
                }
            }
            0x802BDF3C => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDF84; return;
                } else {
                    cur_pc = 0x802BDF48;
                }
            }
            0x802BDF48 => {
                cyc += 12;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[11] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802BDF78u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdf78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDF78 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BDFBC;
                } else {
                    cur_pc = 0x802BDF84;
                }
            }
            0x802BDF84 => {
                cyc += 12;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[14] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802BDFB4u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802BDFB4 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                cur_pc = 0x802BDFBC;
            }
            0x802BDFBC => {
                cyc += 5;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[30] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE058; return;
                } else {
                    cur_pc = 0x802BDFD0;
                }
            }
            0x802BDFD0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[30] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE0FC; return;
                } else {
                    cur_pc = 0x802BDFD8;
                }
            }
            0x802BDFD8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE104; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BDFE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bdfe0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BDFE0 => {
                cyc += 18;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[14] = ((n.r[30] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[13] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[14] = n.lo;
                n.divu(n.r[14] as u32, n.r[12] as u32);
                n.r[14] = n.lo;
                n.r[14] = n.lo;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE02C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE028; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

