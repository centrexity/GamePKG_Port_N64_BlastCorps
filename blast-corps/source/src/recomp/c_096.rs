// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802A71BC {
            if v_pc < 0x802A68A8 {
                if v_pc < 0x802A63FC {
                    if v_pc < 0x802A61B4 {
                        if v_pc >= 0x802A6010 && v_pc <= 0x802A6098 { f_802a6010(n); }
                        else                         if v_pc >= 0x802A60A4 && v_pc <= 0x802A60A4 { f_802a60a4(n); }
                        else                         if v_pc >= 0x802A6124 && v_pc <= 0x802A61A4 { f_802a6124(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A61B4 && v_pc <= 0x802A6250 { f_802a61b4(n); }
                        else                         if v_pc >= 0x802A6258 && v_pc <= 0x802A62CC { f_802a6258(n); }
                        else                         if v_pc >= 0x802A62D8 && v_pc <= 0x802A6364 { f_802a62d8(n); }
                        else                         if v_pc >= 0x802A636C && v_pc <= 0x802A63EC { f_802a636c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A6638 {
                        if v_pc >= 0x802A63FC && v_pc <= 0x802A6478 { f_802a63fc(n); }
                        else                         if v_pc >= 0x802A647C && v_pc <= 0x802A64E8 { f_802a647c(n); }
                        else                         if v_pc >= 0x802A6524 && v_pc <= 0x802A658C { f_802a6524(n); }
                        else                         if v_pc >= 0x802A6594 && v_pc <= 0x802A6630 { f_802a6594(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A6638 && v_pc <= 0x802A66D8 { f_802a6638(n); }
                        else                         if v_pc >= 0x802A66E4 && v_pc <= 0x802A6778 { f_802a66e4(n); }
                        else                         if v_pc >= 0x802A678C && v_pc <= 0x802A6820 { f_802a678c(n); }
                        else                         if v_pc >= 0x802A682C && v_pc <= 0x802A689C { f_802a682c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A6D34 {
                    if v_pc < 0x802A6B0C {
                        if v_pc >= 0x802A68A8 && v_pc <= 0x802A68D4 { f_802a68a8(n); }
                        else                         if v_pc >= 0x802A6958 && v_pc <= 0x802A69E4 { f_802a6958(n); }
                        else                         if v_pc >= 0x802A69F4 && v_pc <= 0x802A6A74 { f_802a69f4(n); }
                        else                         if v_pc >= 0x802A6A80 && v_pc <= 0x802A6B08 { f_802a6a80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A6B0C && v_pc <= 0x802A6B84 { f_802a6b0c(n); }
                        else                         if v_pc >= 0x802A6B8C && v_pc <= 0x802A6B8C { f_802a6b8c(n); }
                        else                         if v_pc >= 0x802A6C10 && v_pc <= 0x802A6C10 { f_802a6c10(n); }
                        else                         if v_pc >= 0x802A6C90 && v_pc <= 0x802A6D10 { f_802a6c90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A6F98 {
                        if v_pc >= 0x802A6D34 && v_pc <= 0x802A6D98 { f_802a6d34(n); }
                        else                         if v_pc >= 0x802A6DE8 && v_pc <= 0x802A6E5C { f_802a6de8(n); }
                        else                         if v_pc >= 0x802A6E64 && v_pc <= 0x802A6EE4 { f_802a6e64(n); }
                        else                         if v_pc >= 0x802A6F00 && v_pc <= 0x802A6F6C { f_802a6f00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A6F98 && v_pc <= 0x802A701C { f_802a6f98(n); }
                        else                         if v_pc >= 0x802A7028 && v_pc <= 0x802A7098 { f_802a7028(n); }
                        else                         if v_pc >= 0x802A70A4 && v_pc <= 0x802A7120 { f_802a70a4(n); }
                        else                         if v_pc >= 0x802A712C && v_pc <= 0x802A71B8 { f_802a712c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802A78A0 {
                if v_pc < 0x802A74BC {
                    if v_pc < 0x802A731C {
                        if v_pc >= 0x802A71BC && v_pc <= 0x802A724C { f_802a71bc(n); }
                        else                         if v_pc >= 0x802A7254 && v_pc <= 0x802A72B4 { f_802a7254(n); }
                        else                         if v_pc >= 0x802A72B8 && v_pc <= 0x802A7310 { f_802a72b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A731C && v_pc <= 0x802A7378 { f_802a731c(n); }
                        else                         if v_pc >= 0x802A737C && v_pc <= 0x802A73C8 { f_802a737c(n); }
                        else                         if v_pc >= 0x802A73D8 && v_pc <= 0x802A7440 { f_802a73d8(n); }
                        else                         if v_pc >= 0x802A7444 && v_pc <= 0x802A74B4 { f_802a7444(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A7648 {
                        if v_pc >= 0x802A74BC && v_pc <= 0x802A750C { f_802a74bc(n); }
                        else                         if v_pc >= 0x802A7514 && v_pc <= 0x802A753C { f_802a7514(n); }
                        else                         if v_pc >= 0x802A754C && v_pc <= 0x802A75CC { f_802a754c(n); }
                        else                         if v_pc >= 0x802A75DC && v_pc <= 0x802A7630 { f_802a75dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A7648 && v_pc <= 0x802A76DC { f_802a7648(n); }
                        else                         if v_pc >= 0x802A76E4 && v_pc <= 0x802A7764 { f_802a76e4(n); }
                        else                         if v_pc >= 0x802A7788 && v_pc <= 0x802A7818 { f_802a7788(n); }
                        else                         if v_pc >= 0x802A781C && v_pc <= 0x802A7894 { f_802a781c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A7CB0 {
                    if v_pc < 0x802A7A94 {
                        if v_pc >= 0x802A78A0 && v_pc <= 0x802A7908 { f_802a78a0(n); }
                        else                         if v_pc >= 0x802A7914 && v_pc <= 0x802A7980 { f_802a7914(n); }
                        else                         if v_pc >= 0x802A7988 && v_pc <= 0x802A79F0 { f_802a7988(n); }
                        else                         if v_pc >= 0x802A79FC && v_pc <= 0x802A7A90 { f_802a79fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A7A94 && v_pc <= 0x802A7B20 { f_802a7a94(n); }
                        else                         if v_pc >= 0x802A7B24 && v_pc <= 0x802A7B98 { f_802a7b24(n); }
                        else                         if v_pc >= 0x802A7BA0 && v_pc <= 0x802A7C28 { f_802a7ba0(n); }
                        else                         if v_pc >= 0x802A7C2C && v_pc <= 0x802A7C9C { f_802a7c2c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A7E70 {
                        if v_pc >= 0x802A7CB0 && v_pc <= 0x802A7D3C { f_802a7cb0(n); }
                        else                         if v_pc >= 0x802A7D40 && v_pc <= 0x802A7DA8 { f_802a7d40(n); }
                        else                         if v_pc >= 0x802A7DB4 && v_pc <= 0x802A7E04 { f_802a7db4(n); }
                        else                         if v_pc >= 0x802A7E0C && v_pc <= 0x802A7E5C { f_802a7e0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A7E70 && v_pc <= 0x802A7ED4 { f_802a7e70(n); }
                        else                         if v_pc >= 0x802A7EE4 && v_pc <= 0x802A7F50 { f_802a7ee4(n); }
                        else                         if v_pc >= 0x802A7F60 && v_pc <= 0x802A7FA4 { f_802a7f60(n); }
                        else                         if v_pc >= 0x802A7FB4 && v_pc <= 0x802A7FFC { f_802a7fb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802A6010 || nxt > 0x802A7FFC { return; }
    }
}

pub fn f_802a6010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6010 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A6010); return;
            }
            0x802A6014 => {
                cyc += 2;
                n.w16((n.r[1] as u32).wrapping_sub(0x4870), n.r[3] as u16);
                cur_pc = 0x802A6018;
            }
            0x802A6018 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5C34)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802A6094;
            }
            0x802A6094 => {
                cyc += 2;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                cur_pc = 0x802A6098;
            }
            0x802A6098 => {
                cyc += 3;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[31] = 0xFFFFFFFF802A60A4u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a60a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A60A4 => {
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
                n.cycles = cyc; n.pc = 0x802A6124; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6124 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.r[5] = n.r[3];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5C48)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802A61A4;
            }
            0x802A61A4 => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[31] = 0xFFFFFFFF802A61B4u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a61b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A61B4 => {
                cyc += 33;
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.multu(n.r[3] as u32, n.r[4] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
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
                n.r[3] = n.lo;
                cur_pc = 0x802A6234;
            }
            0x802A6234 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4874), n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[3] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802A6250;
            }
            0x802A6250 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6264; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A6258; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6258(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6258 => {
                cyc += 3;
                n.w32((n.r[2] as u32).wrapping_add(0x1000), 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6250; return;
                } else {
                    cur_pc = 0x802A6264;
                }
            }
            0x802A6264 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A6274 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[22]);
                n.w8((n.r[1] as u32).wrapping_sub(0x486E), n.r[7] as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4B70)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFA770)) as i32 as i64 as u64;
                n.r[4] = 0x10u64;
                cur_pc = 0x802A62B4;
            }
            0x802A62B4 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6478; return;
                } else {
                    cur_pc = 0x802A62BC;
                }
            }
            0x802A62BC => {
                cyc += 4;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x33)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A62D8; return;
                } else {
                    cur_pc = 0x802A62CC;
                }
            }
            0x802A62CC => {
                cyc += 3;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A62B4; return; }
                    cur_pc = 0x802A62B4;
                } else {
                    n.cycles = cyc; n.pc = 0x802A62D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a62d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A62D8 => {
                cyc += 12;
                n.r[3] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[4] = n.r8((n.r[8] as u32).wrapping_add(0x3)) as u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFB770)) as i32 as i64 as u64;
                n.multu(n.r[3] as u32, n.r[4] as u32);
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[6] = 0x10u64;
                n.r[22] = 0x0u64;
                n.r[3] = n.lo;
                cur_pc = 0x802A6304;
            }
            0x802A6304 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802A633C;
                } else {
                    cur_pc = 0x802A630C;
                }
            }
            0x802A630C => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6478; return;
                } else {
                    cur_pc = 0x802A6314;
                }
            }
            0x802A6314 => {
                cyc += 4;
                n.r[7] = n.r8(n.r[5] as u32) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    cur_pc = 0x802A6330;
                } else {
                    cur_pc = 0x802A6324;
                }
            }
            0x802A6324 => {
                cyc += 4;
                n.w8(n.r[4] as u32, n.r[22] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802A6330;
            }
            0x802A6330 => {
                cyc += 3;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6304; return; }
                    cur_pc = 0x802A6304;
                } else {
                    cur_pc = 0x802A633C;
                }
            }
            0x802A633C => {
                cyc += 11;
                n.r[3] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[4] = n.r8((n.r[8] as u32).wrapping_add(0x3)) as u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFB770)) as i32 as i64 as u64;
                n.multu(n.r[3] as u32, n.r[4] as u32);
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[22] = 0x1u64;
                n.r[3] = n.lo;
                cur_pc = 0x802A6364;
            }
            0x802A6364 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6384; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A636C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a636c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A636C => {
                cyc += 6;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[6] as u32, n.r[22] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6364; return;
                } else {
                    cur_pc = 0x802A6384;
                }
            }
            0x802A6384 => {
                cyc += 12;
                n.r[3] = 0x1u64;
                n.w8((n.r[2] as u32).wrapping_add(0x33), n.r[3] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x486E)) as u64;
                n.r[1] = 0x1u64;
                n.w32(n.r[2] as u32, n.r[8] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w8((n.r[2] as u32).wrapping_add(0x34), n.r[10] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x32), 0u64 as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x35), n.r[21] as u8);
                let b_taken = n.r[10] == n.r[1];
                n.w8((n.r[2] as u32).wrapping_add(0x3B), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x802A63E4;
                } else {
                    cur_pc = 0x802A63B4;
                }
            }
            0x802A63B4 => {
                cyc += 12;
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x14), n.r[17] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x18), n.r[18] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x1C), n.r[19] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x2C), n.r[20] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_add(0x36), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6458; return;
                } else {
                    cur_pc = 0x802A63E4;
                }
            }
            0x802A63E4 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6450; return;
                } else {
                    cur_pc = 0x802A63EC;
                }
            }
            0x802A63EC => {
                cyc += 4;
                n.r[5] = n.r[2];
                n.r[2] = n.r[11];
                n.r[31] = 0xFFFFFFFF802A63FCu64;
                n.r[3] = n.r[12];
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a63fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A63FC => {
                cyc += 21;
                n.r[11] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0x0u64;
                n.w8((n.r[5] as u32).wrapping_add(0x34), n.r[10] as u8);
                n.r[10] = 0xFFFFFFFFFC180000u64;
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x2C), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[5] as u32).wrapping_add(0x36), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802A6458;
                } else {
                    cur_pc = 0x802A6450;
                }
            }
            0x802A6450 => {
                cyc += 3;
                n.w8((n.r[2] as u32).wrapping_add(0x30), n.r[11] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x31), n.r[12] as u8);
                cur_pc = 0x802A6458;
            }
            0x802A6458 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A6470;
                } else {
                    cur_pc = 0x802A6468;
                }
            }
            0x802A6468 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6470u64;
                n.r[17] = n.r[23];
                n.cycles = cyc; n.pc = 0x802A11C4; return;
            }
            0x802A6470 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A647C; return;
                } else {
                    cur_pc = 0x802A6478;
                }
            }
            0x802A6478 => {
                cyc += 2;
                n.r[8] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A647C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a647c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A647C => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A64A4 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6524; return;
                } else {
                    cur_pc = 0x802A64E8;
                }
            }
            0x802A64E8 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x6370)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4880), n.r[10] as u32);
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803D0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803E0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5370)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9770)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x487C), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA770)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A655C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A6524; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6524(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6524 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5770)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4880), n.r[10] as u32);
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803D0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x6F70)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803D0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4F70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x487C), n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA770)) as i32 as i64 as u64;
                cur_pc = 0x802A655C;
            }
            0x802A655C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF803C0000u64;
                n.r[30] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4B70)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFFFA770)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A6574u64;
                n.r[13] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A6D34; return;
            }
            0x802A6574 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A66E4; return;
                } else {
                    cur_pc = 0x802A657C;
                }
            }
            0x802A657C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x33)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A66D8; return;
                } else {
                    cur_pc = 0x802A658C;
                }
            }
            0x802A658C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6594u64;
                n.cycles = cyc; n.pc = 0x802A68D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6594(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6594 => {
                cyc += 29;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[28] = n.r8((n.r[12] as u32).wrapping_add(0x35)) as u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.r[20] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.r[21] = n.r16((n.r[15] as u32).wrapping_add(0xC)) as u64;
                n.multu(n.r[2] as u32, n.r[3] as u32);
                n.r[3] = n.r8((n.r[12] as u32).wrapping_add(0x32)) as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as u64;
                n.r[2] = n.lo;
                n.multu(n.r[2] as u32, n.r[3] as u32);
                n.r[3] = n.r16((n.r[15] as u32).wrapping_add(0xA)) as u64;
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.multu(n.r[2] as u32, n.r[3] as u32);
                n.r[18] = n.lo;
                n.r[18] = ((n.r[18] as i32) >> 1) as i64 as u64;
                n.r[22] = n.r[18];
                n.multu(n.r[20] as u32, n.r[21] as u32);
                n.r[19] = n.lo;
                n.r[19] = ((n.r[19] as i32) >> 1) as i64 as u64;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A6604;
            }
            0x802A6604 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6644; return;
                } else {
                    cur_pc = 0x802A660C;
                }
            }
            0x802A660C => {
                cyc += 4;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[18] = n.r[22];
                n.r[23] = n.r[2];
                cur_pc = 0x802A6618;
            }
            0x802A6618 => {
                cyc += 2;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6604; return; }
                    cur_pc = 0x802A6604;
                } else {
                    cur_pc = 0x802A6620;
                }
            }
            0x802A6620 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6628u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6C10; return;
            }
            0x802A6628 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6630u64;
                n.cycles = cyc; n.pc = 0x802A67C4; return;
            }
            0x802A6630 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6638u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6DE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6638 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[18] = ((n.r[18] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6618; return;
                } else {
                    cur_pc = 0x802A6644;
                }
            }
            0x802A6644 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A664Cu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6EB8; return;
            }
            0x802A664C => {
                cyc += 14;
                n.r[14] = n.r[10];
                n.r[10] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x32)) as u64;
                n.r[2] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[2];
                if b_taken {
                    cur_pc = 0x802A668C;
                } else {
                    cur_pc = 0x802A6684;
                }
            }
            0x802A6684 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x32), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x802A66D8;
                } else {
                    cur_pc = 0x802A668C;
                }
            }
            0x802A668C => {
                cyc += 12;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x33), 0u64 as u8);
                n.r[2] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.multu(n.r[2] as u32, n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFB770)) as i32 as i64 as u64;
                n.r[2] = n.lo;
                cur_pc = 0x802A66B8;
            }
            0x802A66B8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A66D8;
                } else {
                    cur_pc = 0x802A66C0;
                }
            }
            0x802A66C0 => {
                cyc += 6;
                n.r[14] = n.r8(n.r[15] as u32) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[14] as u32, 0u64 as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A66B8; return; }
                    cur_pc = 0x802A66B8;
                } else {
                    cur_pc = 0x802A66D8;
                }
            }
            0x802A66D8 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6574; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A66E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a66e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A66E4 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4880)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x487C)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = 0xFFFFFFFF802A6714u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6748; return;
            }
            0x802A6714 => {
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
            0x802A6748 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x4878)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x4874)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                cur_pc = 0x802A6764;
            }
            0x802A6764 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A67A4; return;
                } else {
                    cur_pc = 0x802A676C;
                }
            }
            0x802A676C => {
                cyc += 3;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6764; return; }
                    cur_pc = 0x802A6764;
                } else {
                    cur_pc = 0x802A6778;
                }
            }
            0x802A6778 => {
                cyc += 5;
                n.r[5] = n.r16((n.r[2] as u32).wrapping_add(0x1004)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (61i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[2] as u32).wrapping_add(0x1004), n.r[5] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A678C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a678c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A678C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6764; return;
                } else {
                    cur_pc = 0x802A6794;
                }
            }
            0x802A6794 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x1000), 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6764; return;
                } else {
                    cur_pc = 0x802A67A4;
                }
            }
            0x802A67A4 => {
                cyc += 8;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x4870)) as i16 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4870), n.r[5] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A67C4 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x4878)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x4874)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[12] as u32).wrapping_add(0x32)) as u64;
                n.r[6] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                cur_pc = 0x802A67F8;
            }
            0x802A67F8 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A682C; return;
                } else {
                    cur_pc = 0x802A6800;
                }
            }
            0x802A6800 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[2] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A67F8; return; }
                    cur_pc = 0x802A67F8;
                } else {
                    cur_pc = 0x802A680C;
                }
            }
            0x802A680C => {
                cyc += 2;
                let b_taken = n.r[6] != n.r[7];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A67F8; return; }
                    cur_pc = 0x802A67F8;
                } else {
                    cur_pc = 0x802A6814;
                }
            }
            0x802A6814 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[2] as u32).wrapping_add(0x1006)) as u64;
                let b_taken = n.r[5] != n.r[7];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A67F8; return; }
                    cur_pc = 0x802A67F8;
                } else {
                    cur_pc = 0x802A6820;
                }
            }
            0x802A6820 => {
                cyc += 3;
                n.r[17] = ((n.r[2] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_add(0x1004), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A68B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A682C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a682c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A682C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x4870)) as i16 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A689C;
                } else {
                    cur_pc = 0x802A683C;
                }
            }
            0x802A683C => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF80300000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x5C10)) as i32 as i64 as u64;
                cur_pc = 0x802A6844;
            }
            0x802A6844 => {
                cyc += 3;
                n.r[7] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[6];
                if b_taken {
                    cur_pc = 0x802A6860;
                } else {
                    cur_pc = 0x802A6850;
                }
            }
            0x802A6850 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802A689C;
                } else {
                    cur_pc = 0x802A6858;
                }
            }
            0x802A6858 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6844; return; }
                    cur_pc = 0x802A6844;
                } else {
                    cur_pc = 0x802A6860;
                }
            }
            0x802A6860 => {
                cyc += 6;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4870), n.r[2] as u16);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x4878)) as i32 as i64 as u64;
                cur_pc = 0x802A6874;
            }
            0x802A6874 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802A6888;
                } else {
                    cur_pc = 0x802A6880;
                }
            }
            0x802A6880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6874; return; }
                    cur_pc = 0x802A6874;
                } else {
                    cur_pc = 0x802A6888;
                }
            }
            0x802A6888 => {
                cyc += 5;
                n.w32((n.r[2] as u32).wrapping_add(0x1000), n.r[6] as u32);
                n.w8((n.r[2] as u32).wrapping_add(0x1006), n.r[5] as u8);
                n.w16((n.r[2] as u32).wrapping_add(0x1004), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[2] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A68A8; return;
                } else {
                    cur_pc = 0x802A689C;
                }
            }
            0x802A689C => {
                cyc += 4;
                n.r[14] = n.r8(n.r[4] as u32) as u64;
                n.r[14] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[17] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A68A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a68a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A68A8 => {
                cyc += 3;
                n.r[14] = n.r16(n.r[25] as u32) as u64;
                n.r[31] = 0xFFFFFFFF802A68B4u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A1074; return;
            }
            0x802A68B4 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A68D4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[31] = 0xFFFFFFFF802A6958u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x802A6EB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6958 => {
                cyc += 17;
                n.r[2] = n.r[10];
                n.r[10] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[18] = 0x1FFF0000u64;
                n.r[18] = n.r[18] | 0xFFFFu64;
                n.r[18] = n.r[18] & n.r[8];
                n.r[1] = 0x1040000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[18] as u32);
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[10] as u32);
                n.r[18] = n.r[8];
                n.r[8] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r[18];
                n.r[9] = n.r[8];
                n.r[31] = 0xFFFFFFFF802A699Cu64;
                n.r[10] = n.r[8];
                n.cycles = cyc; n.pc = 0x802ACC68; return;
            }
            0x802A699C => {
                cyc += 4;
                n.r[2] = n.r8((n.r[12] as u32).wrapping_add(0x34)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6A68; return;
                } else {
                    cur_pc = 0x802A69AC;
                }
            }
            0x802A69AC => {
                cyc += 6;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[12] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A69F4; return;
                } else {
                    cur_pc = 0x802A69C4;
                }
            }
            0x802A69C4 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[2] as u32);
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A69E4;
                } else {
                    cur_pc = 0x802A69E0;
                }
            }
            0x802A69E0 => {
                cyc += 2;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A69E4;
            }
            0x802A69E4 => {
                cyc += 5;
                n.r[14] = ((n.r[2] as i32) >> 2) as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A69F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a69f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A69F4 => {
                cyc += 28;
                n.r[11] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x36), n.r[11] as u8);
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[2] as u32);
                n.r[11] = n.lo;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[14] = ((n.r[14] as i32) >> 11) as i64 as u64;
                n.multu(n.r[11] as u32, n.r[2] as u32);
                n.r[11] = n.lo;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[15] = ((n.r[15] as i32) >> 11) as i64 as u64;
                n.multu(n.r[11] as u32, n.r[2] as u32);
                n.r[11] = n.lo;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x10), n.r[16] as u32);
                cur_pc = 0x802A6A60;
            }
            0x802A6A60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as i32) >> 11) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6A80; return;
                } else {
                    cur_pc = 0x802A6A68;
                }
            }
            0x802A6A68 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[12] as u32).wrapping_add(0x30)) as u64;
                n.r[31] = 0xFFFFFFFF802A6A74u64;
                n.r[3] = n.r8((n.r[12] as u32).wrapping_add(0x31)) as u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802A6A74 => {
                cyc += 4;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6A80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6a80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6A80 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) >> 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) >> 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A6AB4u64;
                n.r[13] = ((n.r[13] as u32) >> 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802A6AB4 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x802A6AC0;
                } else {
                    cur_pc = 0x802A6ABC;
                }
            }
            0x802A6ABC => {
                cyc += 2;
                n.r[17] = 0x1u64;
                cur_pc = 0x802A6AC0;
            }
            0x802A6AC0 => {
                cyc += 7;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = n.r[12] << 27;
                n.ddiv(n.r[12] as i64, n.r[17] as i64);
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x802A6AE0;
                } else {
                    cur_pc = 0x802A6ADC;
                }
            }
            0x802A6ADC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A6ADC); return;
            }
            0x802A6AE0 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[17] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    cur_pc = 0x802A6AFC;
                } else {
                    cur_pc = 0x802A6AEC;
                }
            }
            0x802A6AEC => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A6AFC;
                } else {
                    cur_pc = 0x802A6AF8;
                }
            }
            0x802A6AF8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A6AF8); return;
            }
            0x802A6AFC => {
                cyc += 3;
                n.r[11] = n.lo;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[3] = (n.r[11] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6B0C; return;
                } else {
                    cur_pc = 0x802A6B08;
                }
            }
            0x802A6B08 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A6B0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6b0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6B0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6B14u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802A6B14 => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) < 0;
                n.r[8] = ((n.r[30] as i32) >> 4) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A6B24;
                } else {
                    cur_pc = 0x802A6B1C;
                }
            }
            0x802A6B1C => {
                cyc += 3;
                n.r[11] = 0xFFFu64;
                n.r[8] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A6B24;
            }
            0x802A6B24 => {
                cyc += 3;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A6B30u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACBDC; return;
            }
            0x802A6B30 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A6B3Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802A6B3C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4452)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[8] = n.r16(n.r[8] as u32) as u64;
                n.r[31] = 0xFFFFFFFF802A6B54u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACAC4; return;
            }
            0x802A6B54 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A6B60u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802A6B60 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A6B78u64;
                n.r[10] = ((n.r[16] as u32) << 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802A6B78 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A6B84u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802A6B84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6B8Cu64;
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6b8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6B8C => {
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

pub fn f_802a6c10(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6C10 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[22]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.r[6] = n.r8((n.r[15] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = n.r8((n.r[15] as u32).wrapping_add(0x7)) as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x8)) as u64;
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x9)) as u64;
                n.r[4] = ((n.r[3] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[21] as u32) << 5) as i32 as i64 as u64;
                n.r[20] = ((n.r[18] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[22] = ((n.r[19] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[18] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[19] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x6), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x8), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0xA), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[20] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x12), n.r[19] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x14), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x16), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x18), n.r[4] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x1A), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x802A6C90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6c90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6C90 => {
                cyc += 33;
                n.w16((n.r[9] as u32).wrapping_add(0x20), n.r[18] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x22), n.r[22] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x24), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x26), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x28), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x2A), n.r[5] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x30), n.r[20] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x32), n.r[22] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x34), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x36), 0u64 as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x38), n.r[4] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x3A), n.r[5] as u16);
                n.w8((n.r[9] as u32).wrapping_add(0xC), n.r[6] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x1C), n.r[6] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x2C), n.r[6] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x3C), n.r[6] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0xD), n.r[7] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x1D), n.r[7] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x2D), n.r[7] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x3D), n.r[7] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0xE), n.r[8] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x1E), n.r[8] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x2E), n.r[8] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x3E), n.r[8] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0xF), n.r[10] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x1F), n.r[10] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x2F), n.r[10] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x3F), n.r[10] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                cur_pc = 0x802A6D10;
            }
            0x802A6D10 => {
                cyc += 9;
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6d34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6D34 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[25]);
                n.r[31] = 0xFFFFFFFF802A6D84u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x4880)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257540; return;
            }
            0x802A6D84 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4880), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802A6D98u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x487C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257540; return;
            }
            0x802A6D98 => {
                cyc += 20;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x487C), n.r[2] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6de8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6DE8 => {
                cyc += 21;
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
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[28]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A6E3Cu64;
                n.r[16] = n.r[12];
                n.cycles = cyc; n.pc = 0x802A6EB8; return;
            }
            0x802A6E3C => {
                cyc += 8;
                n.r[4] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[6] = n.r[17];
                n.r[7] = n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[3] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802A6E5Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[28] as u32);
                n.cycles = cyc; n.pc = 0x802575F4; return;
            }
            0x802A6E5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A6E64u64;
                n.r[12] = n.r[16];
                n.cycles = cyc; n.pc = 0x802A6EB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6e64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6E64 => {
                cyc += 21;
                n.w32(n.r[10] as u32, n.r[2] as u32);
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
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A6EB8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r8((n.r[12] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A6EDC;
                } else {
                    cur_pc = 0x802A6ED0;
                }
            }
            0x802A6ED0 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB784)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A6EE4;
                } else {
                    cur_pc = 0x802A6EDC;
                }
            }
            0x802A6EDC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB780)) as i32 as i64 as u64;
                cur_pc = 0x802A6EE4;
            }
            0x802A6EE4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6f00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6F00 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C10)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                let b_taken = n.r[2] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                if b_taken {
                    cur_pc = 0x802A6F54;
                } else {
                    cur_pc = 0x802A6F20;
                }
            }
            0x802A6F20 => {
                cyc += 3;
                n.r[2] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[3] = 0x5u64;
                cur_pc = 0x802A6F28;
            }
            0x802A6F28 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802A6F54;
                } else {
                    cur_pc = 0x802A6F30;
                }
            }
            0x802A6F30 => {
                cyc += 9;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x4), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A6F28; return; }
                    cur_pc = 0x802A6F28;
                } else {
                    cur_pc = 0x802A6F54;
                }
            }
            0x802A6F54 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A6F6C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x7410)) as u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x7412)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6FC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A6F98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a6f98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A6F98 => {
                cyc += 8;
                n.r[4] = 0xFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 1) as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A6FC0;
                } else {
                    cur_pc = 0x802A6FB8;
                }
            }
            0x802A6FB8 => {
                cyc += 3;
                n.r[3] = 0xFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A6FC0;
            }
            0x802A6FC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802A6FD0;
                } else {
                    cur_pc = 0x802A6FC8;
                }
            }
            0x802A6FC8 => {
                cyc += 3;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32) >> 1) as i32 as i64 as u64;
                cur_pc = 0x802A6FD0;
            }
            0x802A6FD0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A6FE4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                let b_taken = n.r[3] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7058; return;
                } else {
                    cur_pc = 0x802A7004;
                }
            }
            0x802A7004 => {
                cyc += 3;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A7018;
                } else {
                    cur_pc = 0x802A7010;
                }
            }
            0x802A7010 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802A701C;
                } else {
                    cur_pc = 0x802A7018;
                }
            }
            0x802A7018 => {
                cyc += 2;
                n.r[4] = 0x1u64;
                cur_pc = 0x802A701C;
            }
            0x802A701C => {
                cyc += 3;
                n.w8((n.r[28] as u32).wrapping_add(0xA5), n.r[4] as u8);
                let b_taken = (n.r[3] as i64) < 0;
                n.r[6] = (0u32.wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7040; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7028; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7028 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7054;
                } else {
                    cur_pc = 0x802A7038;
                }
            }
            0x802A7038 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r[5];
                if b_taken {
                    cur_pc = 0x802A7054;
                } else {
                    cur_pc = 0x802A7040;
                }
            }
            0x802A7040 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[6] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7054;
                } else {
                    cur_pc = 0x802A7050;
                }
            }
            0x802A7050 => {
                cyc += 2;
                n.r[3] = n.r[6];
                cur_pc = 0x802A7054;
            }
            0x802A7054 => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                cur_pc = 0x802A7058;
            }
            0x802A7058 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7070 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                let b_taken = (n.r[2] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A7094;
                } else {
                    cur_pc = 0x802A708C;
                }
            }
            0x802A708C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802A7098;
                } else {
                    cur_pc = 0x802A7094;
                }
            }
            0x802A7094 => {
                cyc += 2;
                n.r[3] = 0x1u64;
                cur_pc = 0x802A7098;
            }
            0x802A7098 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA5)) as i8 as i64 as u64;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A70BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A70A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a70a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A70A4 => {
                cyc += 4;
                n.r[3] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A70C0;
                } else {
                    cur_pc = 0x802A70B4;
                }
            }
            0x802A70B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A70C0;
                } else {
                    cur_pc = 0x802A70BC;
                }
            }
            0x802A70BC => {
                cyc += 2;
                n.r[3] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                cur_pc = 0x802A70C0;
            }
            0x802A70C0 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[3] as u16);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A70D8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = ((n.r[2] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                let b_taken = (n.r[3] as i64) >= 0;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                if b_taken {
                    cur_pc = 0x802A7100;
                } else {
                    cur_pc = 0x802A70FC;
                }
            }
            0x802A70FC => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802A7100;
            }
            0x802A7100 => {
                cyc += 4;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7114;
                } else {
                    cur_pc = 0x802A7110;
                }
            }
            0x802A7110 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802A7114;
            }
            0x802A7114 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A713C; return;
                } else {
                    cur_pc = 0x802A7120;
                }
            }
            0x802A7120 => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A71C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A712C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a712c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A712C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A71C0; return;
                } else {
                    cur_pc = 0x802A7134;
                }
            }
            0x802A7134 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A7150;
                } else {
                    cur_pc = 0x802A713C;
                }
            }
            0x802A713C => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7150;
                } else {
                    cur_pc = 0x802A7148;
                }
            }
            0x802A7148 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A71C0; return;
                } else {
                    cur_pc = 0x802A7150;
                }
            }
            0x802A7150 => {
                cyc += 4;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7164;
                } else {
                    cur_pc = 0x802A7160;
                }
            }
            0x802A7160 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802A7164;
            }
            0x802A7164 => {
                cyc += 12;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[5] = (0u32.wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[5] as u16);
                n.r[4] = n.r16(n.r[3] as u32) as u64;
                n.r[2] = 0x800u64;
                n.r[5] = 0xFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7198;
                } else {
                    cur_pc = 0x802A7194;
                }
            }
            0x802A7194 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7198;
            }
            0x802A7198 => {
                cyc += 8;
                n.w16(n.r[3] as u32, n.r[4] as u16);
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[3] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A71BC; return;
                } else {
                    cur_pc = 0x802A71B8;
                }
            }
            0x802A71B8 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A71BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a71bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A71BC => {
                cyc += 2;
                n.w16(n.r[3] as u32, n.r[4] as u16);
                cur_pc = 0x802A71C0;
            }
            0x802A71C0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A71DC => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x7410)) as u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x7412)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                let b_taken = n.r[1] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A725C; return;
                } else {
                    cur_pc = 0x802A7218;
                }
            }
            0x802A7218 => {
                cyc += 4;
                n.r[9] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A722C;
                } else {
                    cur_pc = 0x802A7228;
                }
            }
            0x802A7228 => {
                cyc += 2;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF000)) as i32 as i64 as u64;
                cur_pc = 0x802A722C;
            }
            0x802A722C => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7238;
                } else {
                    cur_pc = 0x802A7234;
                }
            }
            0x802A7234 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                cur_pc = 0x802A7238;
            }
            0x802A7238 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A728C; return;
                } else {
                    cur_pc = 0x802A7244;
                }
            }
            0x802A7244 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7280; return;
                } else {
                    cur_pc = 0x802A724C;
                }
            }
            0x802A724C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7280; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7254; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7254(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7254 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A728C;
                } else {
                    cur_pc = 0x802A725C;
                }
            }
            0x802A725C => {
                cyc += 5;
                n.r[9] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A728C;
                } else {
                    cur_pc = 0x802A7270;
                }
            }
            0x802A7270 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A728C;
                } else {
                    cur_pc = 0x802A7278;
                }
            }
            0x802A7278 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A728C;
                } else {
                    cur_pc = 0x802A7280;
                }
            }
            0x802A7280 => {
                cyc += 3;
                n.r[4] = n.r[5];
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7444; return;
                } else {
                    cur_pc = 0x802A728C;
                }
            }
            0x802A728C => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A72DC; return;
                } else {
                    cur_pc = 0x802A7298;
                }
            }
            0x802A7298 => {
                cyc += 4;
                n.r[9] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A72AC;
                } else {
                    cur_pc = 0x802A72A8;
                }
            }
            0x802A72A8 => {
                cyc += 2;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF000)) as i32 as i64 as u64;
                cur_pc = 0x802A72AC;
            }
            0x802A72AC => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A72B8; return;
                } else {
                    cur_pc = 0x802A72B4;
                }
            }
            0x802A72B4 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A72B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a72b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A72B8 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7300;
                } else {
                    cur_pc = 0x802A72C4;
                }
            }
            0x802A72C4 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A73C8; return;
                } else {
                    cur_pc = 0x802A72CC;
                }
            }
            0x802A72CC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A73C8; return;
                } else {
                    cur_pc = 0x802A72D4;
                }
            }
            0x802A72D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A7300;
                } else {
                    cur_pc = 0x802A72DC;
                }
            }
            0x802A72DC => {
                cyc += 5;
                n.r[9] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7300;
                } else {
                    cur_pc = 0x802A72F0;
                }
            }
            0x802A72F0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7300;
                } else {
                    cur_pc = 0x802A72F8;
                }
            }
            0x802A72F8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A73C8; return;
                } else {
                    cur_pc = 0x802A7300;
                }
            }
            0x802A7300 => {
                cyc += 3;
                n.r[8] = ((n.r[2] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7310;
                } else {
                    cur_pc = 0x802A730C;
                }
            }
            0x802A730C => {
                cyc += 2;
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7310;
            }
            0x802A7310 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7324; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A731C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a731c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A731C => {
                cyc += 3;
                n.r[7] = 0xFFFu64;
                n.r[8] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7324;
            }
            0x802A7324 => {
                cyc += 3;
                n.r[6] = ((n.r[3] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7334;
                } else {
                    cur_pc = 0x802A7330;
                }
            }
            0x802A7330 => {
                cyc += 2;
                n.r[6] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7334;
            }
            0x802A7334 => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7348;
                } else {
                    cur_pc = 0x802A7340;
                }
            }
            0x802A7340 => {
                cyc += 3;
                n.r[7] = 0xFFFu64;
                n.r[6] = ((n.r[7] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7348;
            }
            0x802A7348 => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7368;
                } else {
                    cur_pc = 0x802A7354;
                }
            }
            0x802A7354 => {
                cyc += 3;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A737C; return;
                } else {
                    cur_pc = 0x802A7360;
                }
            }
            0x802A7360 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A737C; return;
                } else {
                    cur_pc = 0x802A7368;
                }
            }
            0x802A7368 => {
                cyc += 4;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A737C; return;
                } else {
                    cur_pc = 0x802A7378;
                }
            }
            0x802A7378 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A737C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a737c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A737C => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A73A0;
                } else {
                    cur_pc = 0x802A7388;
                }
            }
            0x802A7388 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A73C8;
                } else {
                    cur_pc = 0x802A7390;
                }
            }
            0x802A7390 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A73C8;
                } else {
                    cur_pc = 0x802A7398;
                }
            }
            0x802A7398 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A73BC;
                } else {
                    cur_pc = 0x802A73A0;
                }
            }
            0x802A73A0 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A73BC;
                } else {
                    cur_pc = 0x802A73AC;
                }
            }
            0x802A73AC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A73BC;
                } else {
                    cur_pc = 0x802A73B4;
                }
            }
            0x802A73B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A73C8;
                } else {
                    cur_pc = 0x802A73BC;
                }
            }
            0x802A73BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A73C4u64;
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802A73C4 => {
                cyc += 2;
                n.r[4] = n.r[2];
                cur_pc = 0x802A73C8;
            }
            0x802A73C8 => {
                cyc += 4;
                n.r[6] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = (n.r[6] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A73DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A73D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a73d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A73D8 => {
                cyc += 2;
                n.r[6] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A73DC;
            }
            0x802A73DC => {
                cyc += 8;
                n.fpu_mtc1(2, n.r[6] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[6] = n.fpu_mfc1(0);
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7420;
                } else {
                    cur_pc = 0x802A73FC;
                }
            }
            0x802A73FC => {
                cyc += 3;
                n.r[5] = ((n.r[4] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[5] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A740C;
                } else {
                    cur_pc = 0x802A7408;
                }
            }
            0x802A7408 => {
                cyc += 2;
                n.r[5] = (0u32.wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A740C;
            }
            0x802A740C => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7440;
                } else {
                    cur_pc = 0x802A7418;
                }
            }
            0x802A7418 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A7438;
                } else {
                    cur_pc = 0x802A7420;
                }
            }
            0x802A7420 => {
                cyc += 4;
                n.r[5] = ((n.r[4] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7438;
                } else {
                    cur_pc = 0x802A7430;
                }
            }
            0x802A7430 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A7440;
                } else {
                    cur_pc = 0x802A7438;
                }
            }
            0x802A7438 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7444; return;
                } else {
                    cur_pc = 0x802A7440;
                }
            }
            0x802A7440 => {
                cyc += 2;
                n.r[5] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7444; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7444 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A746C => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                cur_pc = 0x802A7474;
            }
            0x802A7474 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A753C; return;
                } else {
                    cur_pc = 0x802A7484;
                }
            }
            0x802A7484 => {
                cyc += 3;
                n.r[3] = ((n.r[2] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7494;
                } else {
                    cur_pc = 0x802A7490;
                }
            }
            0x802A7490 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802A7494;
            }
            0x802A7494 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A74A4;
                } else {
                    cur_pc = 0x802A74A0;
                }
            }
            0x802A74A0 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802A74A4;
            }
            0x802A74A4 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A74F0; return;
                } else {
                    cur_pc = 0x802A74AC;
                }
            }
            0x802A74AC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A74CC; return;
                } else {
                    cur_pc = 0x802A74B4;
                }
            }
            0x802A74B4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7530; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A74BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a74bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A74BC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7530; return;
                } else {
                    cur_pc = 0x802A74C4;
                }
            }
            0x802A74C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7538; return;
                } else {
                    cur_pc = 0x802A74CC;
                }
            }
            0x802A74CC => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7538; return;
                } else {
                    cur_pc = 0x802A74D8;
                }
            }
            0x802A74D8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7538; return;
                } else {
                    cur_pc = 0x802A74E0;
                }
            }
            0x802A74E0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7538; return;
                } else {
                    cur_pc = 0x802A74E8;
                }
            }
            0x802A74E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7530; return;
                } else {
                    cur_pc = 0x802A74F0;
                }
            }
            0x802A74F0 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7514; return;
                } else {
                    cur_pc = 0x802A74FC;
                }
            }
            0x802A74FC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7530; return;
                } else {
                    cur_pc = 0x802A7504;
                }
            }
            0x802A7504 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7530; return;
                } else {
                    cur_pc = 0x802A750C;
                }
            }
            0x802A750C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7538; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7514; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7514 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7538;
                } else {
                    cur_pc = 0x802A7520;
                }
            }
            0x802A7520 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A7538;
                } else {
                    cur_pc = 0x802A7528;
                }
            }
            0x802A7528 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7538;
                } else {
                    cur_pc = 0x802A7530;
                }
            }
            0x802A7530 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[4] as u16);
                if b_taken {
                    cur_pc = 0x802A753C;
                } else {
                    cur_pc = 0x802A7538;
                }
            }
            0x802A7538 => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[3] as u16);
                cur_pc = 0x802A753C;
            }
            0x802A753C => {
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

pub fn f_802a754c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A754C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.r[9] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[9] as u8);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = 0x1u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.fpu_mtc1(0, 0u32);
                n.w8((n.r[28] as u32).wrapping_add(0x50), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA0), n.r[9] as u8);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[28] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), 0u32);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x9B), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x9C), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x9D), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x9E), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA1), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA2), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA3), 0u64 as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA4), 0u64 as u8);
                cur_pc = 0x802A75CC;
            }
            0x802A75CC => {
                cyc += 4;
                n.w8((n.r[28] as u32).wrapping_add(0xA5), 0u64 as u8);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(0, n.r[28] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a75dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A75DC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[28]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB7A0)) as i32 as i64 as u64;
                n.r[10] = 0x300u64;
                cur_pc = 0x802A7604;
            }
            0x802A7604 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7624;
                } else {
                    cur_pc = 0x802A760C;
                }
            }
            0x802A760C => {
                cyc += 6;
                n.r[11] = n.r8(n.r[2] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_sub(0x1), n.r[11] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7604; return; }
                    cur_pc = 0x802A7604;
                } else {
                    cur_pc = 0x802A7624;
                }
            }
            0x802A7624 => {
                cyc += 2;
                n.r[10] = 0xA6u64;
                cur_pc = 0x802A7628;
            }
            0x802A7628 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7648; return;
                } else {
                    cur_pc = 0x802A7630;
                }
            }
            0x802A7630 => {
                cyc += 6;
                n.r[11] = n.r8(n.r[28] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_sub(0x1), n.r[11] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7628; return; }
                    cur_pc = 0x802A7628;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7648; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7648(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7648 => {
                cyc += 17;
                n.r[10] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.swl(n.r[8] as u32, n.r[10] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x3), n.r[10] as u32);
                n.r[10] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.swl((n.r[8] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x7), n.r[10] as u32);
                n.r[10] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.swl((n.r[8] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0xB), n.r[10] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A768C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[28]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB7A0)) as i32 as i64 as u64;
                n.r[10] = 0x300u64;
                cur_pc = 0x802A76B8;
            }
            0x802A76B8 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A76D8;
                } else {
                    cur_pc = 0x802A76C0;
                }
            }
            0x802A76C0 => {
                cyc += 6;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x1), n.r[11] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A76B8; return; }
                    cur_pc = 0x802A76B8;
                } else {
                    cur_pc = 0x802A76D8;
                }
            }
            0x802A76D8 => {
                cyc += 2;
                n.r[10] = 0xA6u64;
                cur_pc = 0x802A76DC;
            }
            0x802A76DC => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A76FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A76E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a76e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A76E4 => {
                cyc += 6;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_sub(0x1), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A76DC; return;
                } else {
                    cur_pc = 0x802A76FC;
                }
            }
            0x802A76FC => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802A771C;
                } else {
                    cur_pc = 0x802A7704;
                }
            }
            0x802A7704 => {
                cyc += 6;
                n.r[10] = n.r64(n.r[6] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[10]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A76FC; return; }
                    cur_pc = 0x802A76FC;
                } else {
                    cur_pc = 0x802A771C;
                }
            }
            0x802A771C => {
                cyc += 18;
                n.r[10] = n.lwl(n.r[10], n.r[9] as u32);
                n.r[10] = n.lwr(n.r[10], (n.r[9] as u32).wrapping_add(0x3));
                n.w32(n.r[3] as u32, n.r[10] as u32);
                n.r[10] = n.lwl(n.r[10], (n.r[9] as u32).wrapping_add(0x4));
                n.r[10] = n.lwr(n.r[10], (n.r[9] as u32).wrapping_add(0x7));
                n.w32(n.r[4] as u32, n.r[10] as u32);
                n.r[10] = n.lwl(n.r[10], (n.r[9] as u32).wrapping_add(0x8));
                n.r[10] = n.lwr(n.r[10], (n.r[9] as u32).wrapping_add(0xB));
                n.w32(n.r[5] as u32, n.r[10] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7764 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                let b_taken = n.r[7] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7788; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7788(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7788 => {
                cyc += 4;
                n.r[7] = n.r[4];
                n.r[4] = n.r[5];
                n.r[5] = n.r[7];
                cur_pc = 0x802A7794;
            }
            0x802A7794 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    cur_pc = 0x802A77B4;
                } else {
                    cur_pc = 0x802A779C;
                }
            }
            0x802A779C => {
                cyc += 6;
                n.r[7] = n.r64(n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[5] as u32).wrapping_sub(0x8), n.r[7]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7794; return; }
                    cur_pc = 0x802A7794;
                } else {
                    cur_pc = 0x802A77B4;
                }
            }
            0x802A77B4 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A77D0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[23]);
                n.r[23] = 0xFFFFFFFF80370000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[23] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7820; return;
                } else {
                    cur_pc = 0x802A77EC;
                }
            }
            0x802A77EC => {
                cyc += 3;
                n.r[23] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[23] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A780C;
                } else {
                    cur_pc = 0x802A77F8;
                }
            }
            0x802A77F8 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A781C; return;
                } else {
                    cur_pc = 0x802A7804;
                }
            }
            0x802A7804 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[23] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A781C; return;
                } else {
                    cur_pc = 0x802A780C;
                }
            }
            0x802A780C => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A781C; return;
                } else {
                    cur_pc = 0x802A7818;
                }
            }
            0x802A7818 => {
                cyc += 2;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A781C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a781c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A781C => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[23] as u16);
                cur_pc = 0x802A7820;
            }
            0x802A7820 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7834 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A7844u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802A7844 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A784Cu64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802A784C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A785C => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC22)) as u64;
                cur_pc = 0x802A7864;
            }
            0x802A7864 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A78C0; return;
                } else {
                    cur_pc = 0x802A7874;
                }
            }
            0x802A7874 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD400)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A788C;
                }
            }
            0x802A788C => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A78A8; return;
                } else {
                    cur_pc = 0x802A7894;
                }
            }
            0x802A7894 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A78B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A78A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a78a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A78A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802A78B8;
                } else {
                    cur_pc = 0x802A78A8;
                }
            }
            0x802A78A8 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A78B8;
                } else {
                    cur_pc = 0x802A78B4;
                }
            }
            0x802A78B4 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                cur_pc = 0x802A78B8;
            }
            0x802A78B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A78C0;
                }
            }
            0x802A78C0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x2BF4)) as i8 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7948; return;
                } else {
                    cur_pc = 0x802A78D0;
                }
            }
            0x802A78D0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x22u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7948; return;
                } else {
                    cur_pc = 0x802A78E4;
                }
            }
            0x802A78E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0xBu64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7948; return;
                } else {
                    cur_pc = 0x802A78F8;
                }
            }
            0x802A78F8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7948; return;
                } else {
                    cur_pc = 0x802A7900;
                }
            }
            0x802A7900 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7948; return;
                } else {
                    cur_pc = 0x802A7908;
                }
            }
            0x802A7908 => {
                cyc += 3;
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7930; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7914; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7914 => {
                cyc += 5;
                n.r[8] = n.r16((n.r[17] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as i32) >> 1) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7948;
                } else {
                    cur_pc = 0x802A7928;
                }
            }
            0x802A7928 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x802A7948;
                } else {
                    cur_pc = 0x802A7930;
                }
            }
            0x802A7930 => {
                cyc += 5;
                n.r[8] = n.r16(n.r[17] as u32) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as i32) >> 1) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7948;
                } else {
                    cur_pc = 0x802A7944;
                }
            }
            0x802A7944 => {
                cyc += 2;
                n.w16(n.r[14] as u32, n.r[8] as u16);
                cur_pc = 0x802A7948;
            }
            0x802A7948 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A7950u64;
                n.cycles = cyc; n.pc = 0x802A7D68; return;
            }
            0x802A7950 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC2D)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as i8 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A7964;
                }
            }
            0x802A7964 => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A79B0; return;
                } else {
                    cur_pc = 0x802A796C;
                }
            }
            0x802A796C => {
                cyc += 3;
                n.r[10] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[10] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A79A4; return;
                } else {
                    cur_pc = 0x802A7978;
                }
            }
            0x802A7978 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A7980u64;
                n.cycles = cyc; n.pc = 0x802A7A1C; return;
            }
            0x802A7980 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7988; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7988(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7988 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A7990u64;
                n.cycles = cyc; n.pc = 0x802A7C28; return;
            }
            0x802A7990 => {
                cyc += 5;
                n.mult(n.r[12] as i32, n.r[11] as i32);
                n.r[8] = n.lo;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A79A4;
                }
            }
            0x802A79A4 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A79B0;
                }
            }
            0x802A79B0 => {
                cyc += 3;
                n.r[10] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A79FC; return;
                } else {
                    cur_pc = 0x802A79BC;
                }
            }
            0x802A79BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A79C4u64;
                n.cycles = cyc; n.pc = 0x802A7AAC; return;
            }
            0x802A79C4 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A79CC;
                }
            }
            0x802A79CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A79D4u64;
                n.cycles = cyc; n.pc = 0x802A7C28; return;
            }
            0x802A79D4 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802A79F0;
                } else {
                    cur_pc = 0x802A79DC;
                }
            }
            0x802A79DC => {
                cyc += 5;
                n.mult(n.r[12] as i32, n.r[11] as i32);
                n.r[8] = n.lo;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    cur_pc = 0x802A79F0;
                }
            }
            0x802A79F0 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A79FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a79fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A79FC => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                cur_pc = 0x802A7A04;
            }
            0x802A7A04 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C00), n.r[12] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7A1C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[3] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r16(n.r[17] as u32) as i16 as i64 as u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[4] = 0xFFFFFFFFFFFFFFB0u64;
                n.r[12] = 0x0u64;
                n.mult(n.r[2] as i32, n.r[3] as i32);
                n.r[2] = n.lo;
                n.div(n.r[2] as i32, n.r[4] as i32);
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7A64;
                } else {
                    cur_pc = 0x802A7A60;
                }
            }
            0x802A7A60 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7A60); return;
            }
            0x802A7A64 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[4] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A7A7C;
                } else {
                    cur_pc = 0x802A7A70;
                }
            }
            0x802A7A70 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A7A7C;
                } else {
                    cur_pc = 0x802A7A78;
                }
            }
            0x802A7A78 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7A78); return;
            }
            0x802A7A7C => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[2] = n.lo;
                n.r[1] = if (n.r[10] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7A94; return;
                } else {
                    cur_pc = 0x802A7A90;
                }
            }
            0x802A7A90 => {
                cyc += 2;
                n.r[12] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7A94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7a94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7A94 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7AAC => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[3] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r16((n.r[17] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[4] = 0x50u64;
                n.r[12] = 0x0u64;
                n.mult(n.r[2] as i32, n.r[3] as i32);
                n.r[2] = n.lo;
                n.div(n.r[2] as i32, n.r[4] as i32);
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7AF4;
                } else {
                    cur_pc = 0x802A7AF0;
                }
            }
            0x802A7AF0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7AF0); return;
            }
            0x802A7AF4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[4] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A7B0C;
                } else {
                    cur_pc = 0x802A7B00;
                }
            }
            0x802A7B00 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A7B0C;
                } else {
                    cur_pc = 0x802A7B08;
                }
            }
            0x802A7B08 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7B08); return;
            }
            0x802A7B0C => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[2] = n.lo;
                n.r[1] = if (n.r[2] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7B24; return;
                } else {
                    cur_pc = 0x802A7B20;
                }
            }
            0x802A7B20 => {
                cyc += 2;
                n.r[12] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7B24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7b24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7B24 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7B3C => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC22)) as u64;
                cur_pc = 0x802A7B44;
            }
            0x802A7B44 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7BA0; return;
                } else {
                    cur_pc = 0x802A7B54;
                }
            }
            0x802A7B54 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD400)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7C10; return;
                } else {
                    cur_pc = 0x802A7B6C;
                }
            }
            0x802A7B6C => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A7B88;
                } else {
                    cur_pc = 0x802A7B74;
                }
            }
            0x802A7B74 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A7B98;
                } else {
                    cur_pc = 0x802A7B80;
                }
            }
            0x802A7B80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802A7B98;
                } else {
                    cur_pc = 0x802A7B88;
                }
            }
            0x802A7B88 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802A7B98;
                } else {
                    cur_pc = 0x802A7B94;
                }
            }
            0x802A7B94 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                cur_pc = 0x802A7B98;
            }
            0x802A7B98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7BA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7ba0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7BA0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC1A)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7BC8;
                } else {
                    cur_pc = 0x802A7BB4;
                }
            }
            0x802A7BB4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC1B)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7C10;
                } else {
                    cur_pc = 0x802A7BC8;
                }
            }
            0x802A7BC8 => {
                cyc += 3;
                n.r[10] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A7C08;
                } else {
                    cur_pc = 0x802A7BD4;
                }
            }
            0x802A7BD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A7BDCu64;
                n.cycles = cyc; n.pc = 0x802A7C28; return;
            }
            0x802A7BDC => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7BFC;
                } else {
                    cur_pc = 0x802A7BE4;
                }
            }
            0x802A7BE4 => {
                cyc += 6;
                n.r[11] = 0x4u64;
                n.mult(n.r[12] as i32, n.r[11] as i32);
                n.r[8] = n.lo;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x802A7C10;
                } else {
                    cur_pc = 0x802A7BFC;
                }
            }
            0x802A7BFC => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x802A7C10;
                } else {
                    cur_pc = 0x802A7C08;
                }
            }
            0x802A7C08 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[10] as u16);
                cur_pc = 0x802A7C10;
            }
            0x802A7C10 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C00), n.r[12] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7C28 => {
                cyc += 2;
                n.r[12] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.cycles = cyc; n.pc = 0x802A7C2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7c2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7C2C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[12] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                if b_taken {
                    cur_pc = 0x802A7C4C;
                } else {
                    cur_pc = 0x802A7C40;
                }
            }
            0x802A7C40 => {
                cyc += 3;
                n.r[9] = 0x7u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A7C50;
                } else {
                    cur_pc = 0x802A7C4C;
                }
            }
            0x802A7C4C => {
                cyc += 2;
                n.r[9] = 0x5u64;
                cur_pc = 0x802A7C50;
            }
            0x802A7C50 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x2BF4)) as i8 as i64 as u64;
                n.r[12] = 0x0u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7C68;
                } else {
                    cur_pc = 0x802A7C64;
                }
            }
            0x802A7C64 => {
                cyc += 2;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                cur_pc = 0x802A7C68;
            }
            0x802A7C68 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7C9C;
                } else {
                    cur_pc = 0x802A7C70;
                }
            }
            0x802A7C70 => {
                cyc += 6;
                n.r[13] = n.r16(n.r[17] as u32) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7C68; return; }
                    cur_pc = 0x802A7C68;
                } else {
                    cur_pc = 0x802A7C88;
                }
            }
            0x802A7C88 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[17] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7C68; return; }
                    cur_pc = 0x802A7C68;
                } else {
                    cur_pc = 0x802A7C98;
                }
            }
            0x802A7C98 => {
                cyc += 2;
                n.r[12] = n.r16((n.r[17] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                cur_pc = 0x802A7C9C;
            }
            0x802A7C9C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7cb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7CB0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[12]);
                let b_taken = (n.r[10] as i64) < 0;
                n.r[2] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802A7D2C;
                } else {
                    cur_pc = 0x802A7CD0;
                }
            }
            0x802A7CD0 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A7CEC;
                } else {
                    cur_pc = 0x802A7CE0;
                }
            }
            0x802A7CE0 => {
                cyc += 3;
                n.r[9] = 0x6u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A7CF0;
                } else {
                    cur_pc = 0x802A7CEC;
                }
            }
            0x802A7CEC => {
                cyc += 2;
                n.r[9] = 0x4u64;
                cur_pc = 0x802A7CF0;
            }
            0x802A7CF0 => {
                cyc += 9;
                n.r[12] = 0x6u64;
                n.multu(n.r[9] as u32, n.r[12] as u32);
                n.r[12] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7D18;
                } else {
                    cur_pc = 0x802A7D14;
                }
            }
            0x802A7D14 => {
                cyc += 2;
                n.r[10] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7D18;
            }
            0x802A7D18 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7D50; return;
                } else {
                    cur_pc = 0x802A7D24;
                }
            }
            0x802A7D24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7D4C; return;
                } else {
                    cur_pc = 0x802A7D2C;
                }
            }
            0x802A7D2C => {
                cyc += 4;
                n.r[12] = n.r16((n.r[28] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7D40; return;
                } else {
                    cur_pc = 0x802A7D3C;
                }
            }
            0x802A7D3C => {
                cyc += 2;
                n.r[10] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7D40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7d40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7D40 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7D50;
                } else {
                    cur_pc = 0x802A7D4C;
                }
            }
            0x802A7D4C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802A7D50;
            }
            0x802A7D50 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7D68 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                let b_taken = n.r[15] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7DCC; return;
                } else {
                    cur_pc = 0x802A7D7C;
                }
            }
            0x802A7D7C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E0C; return;
                } else {
                    cur_pc = 0x802A7D88;
                }
            }
            0x802A7D88 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E28; return;
                } else {
                    cur_pc = 0x802A7D90;
                }
            }
            0x802A7D90 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7DC4; return;
                } else {
                    cur_pc = 0x802A7D98;
                }
            }
            0x802A7D98 => {
                cyc += 2;
                n.r[9] = 0x3u64;
                cur_pc = 0x802A7D9C;
            }
            0x802A7D9C => {
                cyc += 3;
                n.r[10] = n.r8(n.r[16] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7DBC; return;
                } else {
                    cur_pc = 0x802A7DA8;
                }
            }
            0x802A7DA8 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A7D9C; return; }
                    cur_pc = 0x802A7D9C;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7DB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7db4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7DB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7DBC;
                }
            }
            0x802A7DBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7DC4;
                }
            }
            0x802A7DC4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7DCC;
                }
            }
            0x802A7DCC => {
                cyc += 4;
                n.r[9] = n.r8(n.r[16] as u32) as u64;
                n.r[10] = n.r8((n.r[16] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7DF4;
                } else {
                    cur_pc = 0x802A7DDC;
                }
            }
            0x802A7DDC => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7DEC;
                } else {
                    cur_pc = 0x802A7DE4;
                }
            }
            0x802A7DE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7DEC;
                }
            }
            0x802A7DEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7DF4;
                }
            }
            0x802A7DF4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7E04;
                } else {
                    cur_pc = 0x802A7DFC;
                }
            }
            0x802A7DFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    cur_pc = 0x802A7E04;
                }
            }
            0x802A7E04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7E5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7E0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7e0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7E0C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A7E20;
                } else {
                    cur_pc = 0x802A7E18;
                }
            }
            0x802A7E18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802A7E5C;
                } else {
                    cur_pc = 0x802A7E20;
                }
            }
            0x802A7E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802A7E5C;
                } else {
                    cur_pc = 0x802A7E28;
                }
            }
            0x802A7E28 => {
                cyc += 4;
                n.r[9] = n.r8(n.r[16] as u32) as u64;
                n.r[11] = 0x0u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7E3C;
                } else {
                    cur_pc = 0x802A7E38;
                }
            }
            0x802A7E38 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802A7E3C;
            }
            0x802A7E3C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7E4C;
                } else {
                    cur_pc = 0x802A7E48;
                }
            }
            0x802A7E48 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802A7E4C;
            }
            0x802A7E4C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[16] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7E5C;
                } else {
                    cur_pc = 0x802A7E58;
                }
            }
            0x802A7E58 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                cur_pc = 0x802A7E5C;
            }
            0x802A7E5C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7E70 => {
                cyc += 3;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7C10)) as u64;
                cur_pc = 0x802A7E78;
            }
            0x802A7E78 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[12] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[21]);
                if b_taken {
                    cur_pc = 0x802A7EC4;
                } else {
                    cur_pc = 0x802A7E88;
                }
            }
            0x802A7E88 => {
                cyc += 5;
                n.r[10] = n.r[19];
                n.r[12] = 0x3u64;
                n.div(n.r[10] as i32, n.r[12] as i32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7EA0;
                } else {
                    cur_pc = 0x802A7E9C;
                }
            }
            0x802A7E9C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7E9C); return;
            }
            0x802A7EA0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A7EB8;
                } else {
                    cur_pc = 0x802A7EAC;
                }
            }
            0x802A7EAC => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A7EB8;
                } else {
                    cur_pc = 0x802A7EB4;
                }
            }
            0x802A7EB4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7EB4); return;
            }
            0x802A7EB8 => {
                cyc += 4;
                n.r[10] = n.lo;
                n.r[19] = ((n.r[19] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7EC4;
            }
            0x802A7EC4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC75)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7EF0; return;
                } else {
                    cur_pc = 0x802A7ED4;
                }
            }
            0x802A7ED4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC34)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7EEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7EE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7ee4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7EE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = 0xC8u64;
                if b_taken {
                    cur_pc = 0x802A7EF0;
                } else {
                    cur_pc = 0x802A7EEC;
                }
            }
            0x802A7EEC => {
                cyc += 2;
                n.r[19] = 0x64u64;
                cur_pc = 0x802A7EF0;
            }
            0x802A7EF0 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC72), n.r[19] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC2C)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as i8 as i64 as u64;
                n.r[12] = n.r16(n.r[20] as u32) as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[21] = (n.r[10] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A7F14;
                } else {
                    cur_pc = 0x802A7F10;
                }
            }
            0x802A7F10 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7F14;
            }
            0x802A7F14 => {
                cyc += 8;
                n.mult(n.r[21] as i32, n.r[19] as i32);
                n.r[21] = 0x50u64;
                n.r[19] = n.lo;
                n.div(n.r[19] as i32, n.r[21] as i32);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7F38;
                } else {
                    cur_pc = 0x802A7F34;
                }
            }
            0x802A7F34 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7F34); return;
            }
            0x802A7F38 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[21] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802A7F50;
                } else {
                    cur_pc = 0x802A7F44;
                }
            }
            0x802A7F44 => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A7F50;
                } else {
                    cur_pc = 0x802A7F4C;
                }
            }
            0x802A7F4C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A7F4C); return;
            }
            0x802A7F50 => {
                cyc += 4;
                n.r[19] = n.lo;
                n.r[19] = n.lo;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7F94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7F60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7F60 => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A7F70;
                } else {
                    cur_pc = 0x802A7F68;
                }
            }
            0x802A7F68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A7F74;
                } else {
                    cur_pc = 0x802A7F70;
                }
            }
            0x802A7F70 => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A7F74;
            }
            0x802A7F74 => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A7F80;
                } else {
                    cur_pc = 0x802A7F7C;
                }
            }
            0x802A7F7C => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                cur_pc = 0x802A7F80;
            }
            0x802A7F80 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A7F90;
                } else {
                    cur_pc = 0x802A7F8C;
                }
            }
            0x802A7F8C => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF000)) as i32 as i64 as u64;
                cur_pc = 0x802A7F90;
            }
            0x802A7F90 => {
                cyc += 2;
                n.w16(n.r[20] as u32, n.r[12] as u16);
                cur_pc = 0x802A7F94;
            }
            0x802A7F94 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x2BF6)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7FBC; return;
                } else {
                    cur_pc = 0x802A7FA4;
                }
            }
            0x802A7FA4 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0x49EE)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A7FBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A7FB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a7fb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A7FB4 => {
                cyc += 3;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2BF8)) as i16 as i64 as u64;
                cur_pc = 0x802A7FBC;
            }
            0x802A7FBC => {
                cyc += 7;
                n.w16(n.r[20] as u32, n.r[12] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w16((n.r[1] as u32).wrapping_add(0xC70), n.r[12] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A7FD8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A7FE8u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[14]);
                n.cycles = cyc; n.pc = 0x802A8314; return;
            }
            0x802A7FE8 => {
                cyc += 5;
                n.r[14] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = n.r16(n.r[20] as u32) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8048; return;
                } else {
                    cur_pc = 0x802A7FFC;
                }
            }
            0x802A7FFC => {
                cyc += 8;
                n.r[12] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.multu(n.r[13] as u32, n.r[12] as u32);
                n.r[13] = n.lo;
                n.div(n.r[13] as i32, n.r[14] as i32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A8020; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A801C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

