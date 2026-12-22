// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8029F008 {
            if v_pc < 0x8029E834 {
                if v_pc < 0x8029E428 {
                    if v_pc < 0x8029E1FC {
                        if v_pc >= 0x8029E008 && v_pc <= 0x8029E06C { f_8029e008(n); }
                        else                         if v_pc >= 0x8029E0AC && v_pc <= 0x8029E12C { f_8029e0ac(n); }
                        else                         if v_pc >= 0x8029E150 && v_pc <= 0x8029E17C { f_8029e150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029E1FC && v_pc <= 0x8029E268 { f_8029e1fc(n); }
                        else                         if v_pc >= 0x8029E270 && v_pc <= 0x8029E314 { f_8029e270(n); }
                        else                         if v_pc >= 0x8029E31C && v_pc <= 0x8029E378 { f_8029e31c(n); }
                        else                         if v_pc >= 0x8029E38C && v_pc <= 0x8029E41C { f_8029e38c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029E658 {
                        if v_pc >= 0x8029E428 && v_pc <= 0x8029E498 { f_8029e428(n); }
                        else                         if v_pc >= 0x8029E4A8 && v_pc <= 0x8029E52C { f_8029e4a8(n); }
                        else                         if v_pc >= 0x8029E540 && v_pc <= 0x8029E598 { f_8029e540(n); }
                        else                         if v_pc >= 0x8029E5AC && v_pc <= 0x8029E64C { f_8029e5ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029E658 && v_pc <= 0x8029E6DC { f_8029e658(n); }
                        else                         if v_pc >= 0x8029E6E4 && v_pc <= 0x8029E71C { f_8029e6e4(n); }
                        else                         if v_pc >= 0x8029E730 && v_pc <= 0x8029E7CC { f_8029e730(n); }
                        else                         if v_pc >= 0x8029E7D8 && v_pc <= 0x8029E82C { f_8029e7d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029EBE4 {
                    if v_pc < 0x8029E9C4 {
                        if v_pc >= 0x8029E834 && v_pc <= 0x8029E8D8 { f_8029e834(n); }
                        else                         if v_pc >= 0x8029E8E0 && v_pc <= 0x8029E924 { f_8029e8e0(n); }
                        else                         if v_pc >= 0x8029E938 && v_pc <= 0x8029E9BC { f_8029e938(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029E9C4 && v_pc <= 0x8029EA18 { f_8029e9c4(n); }
                        else                         if v_pc >= 0x8029EA48 && v_pc <= 0x8029EACC { f_8029ea48(n); }
                        else                         if v_pc >= 0x8029EAD4 && v_pc <= 0x8029EB28 { f_8029ead4(n); }
                        else                         if v_pc >= 0x8029EB58 && v_pc <= 0x8029EBDC { f_8029eb58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029EDEC {
                        if v_pc >= 0x8029EBE4 && v_pc <= 0x8029EC38 { f_8029ebe4(n); }
                        else                         if v_pc >= 0x8029EC68 && v_pc <= 0x8029ECC4 { f_8029ec68(n); }
                        else                         if v_pc >= 0x8029ED00 && v_pc <= 0x8029ED5C { f_8029ed00(n); }
                        else                         if v_pc >= 0x8029ED64 && v_pc <= 0x8029EDE4 { f_8029ed64(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029EDEC && v_pc <= 0x8029EE48 { f_8029edec(n); }
                        else                         if v_pc >= 0x8029EE84 && v_pc <= 0x8029EEE4 { f_8029ee84(n); }
                        else                         if v_pc >= 0x8029EEEC && v_pc <= 0x8029EF6C { f_8029eeec(n); }
                        else                         if v_pc >= 0x8029EF80 && v_pc <= 0x8029EFFC { f_8029ef80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8029F888 {
                if v_pc < 0x8029F3EC {
                    if v_pc < 0x8029F1E8 {
                        if v_pc >= 0x8029F008 && v_pc <= 0x8029F0A0 { f_8029f008(n); }
                        else                         if v_pc >= 0x8029F0AC && v_pc <= 0x8029F110 { f_8029f0ac(n); }
                        else                         if v_pc >= 0x8029F148 && v_pc <= 0x8029F1BC { f_8029f148(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029F1E8 && v_pc <= 0x8029F274 { f_8029f1e8(n); }
                        else                         if v_pc >= 0x8029F27C && v_pc <= 0x8029F2F8 { f_8029f27c(n); }
                        else                         if v_pc >= 0x8029F300 && v_pc <= 0x8029F374 { f_8029f300(n); }
                        else                         if v_pc >= 0x8029F378 && v_pc <= 0x8029F3D0 { f_8029f378(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029F644 {
                        if v_pc >= 0x8029F3EC && v_pc <= 0x8029F444 { f_8029f3ec(n); }
                        else                         if v_pc >= 0x8029F44C && v_pc <= 0x8029F4EC { f_8029f44c(n); }
                        else                         if v_pc >= 0x8029F4F4 && v_pc <= 0x8029F594 { f_8029f4f4(n); }
                        else                         if v_pc >= 0x8029F59C && v_pc <= 0x8029F63C { f_8029f59c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029F644 && v_pc <= 0x8029F6B0 { f_8029f644(n); }
                        else                         if v_pc >= 0x8029F6DC && v_pc <= 0x8029F744 { f_8029f6dc(n); }
                        else                         if v_pc >= 0x8029F760 && v_pc <= 0x8029F7DC { f_8029f760(n); }
                        else                         if v_pc >= 0x8029F7E4 && v_pc <= 0x8029F85C { f_8029f7e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029FC24 {
                    if v_pc < 0x8029F9D4 {
                        if v_pc >= 0x8029F888 && v_pc <= 0x8029F90C { f_8029f888(n); }
                        else                         if v_pc >= 0x8029F914 && v_pc <= 0x8029F914 { f_8029f914(n); }
                        else                         if v_pc >= 0x8029F994 && v_pc <= 0x8029F9C4 { f_8029f994(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029F9D4 && v_pc <= 0x8029F9D4 { f_8029f9d4(n); }
                        else                         if v_pc >= 0x8029FA54 && v_pc <= 0x8029FAE8 { f_8029fa54(n); }
                        else                         if v_pc >= 0x8029FAF0 && v_pc <= 0x8029FB74 { f_8029faf0(n); }
                        else                         if v_pc >= 0x8029FB7C && v_pc <= 0x8029FC0C { f_8029fb7c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029FE30 {
                        if v_pc >= 0x8029FC24 && v_pc <= 0x8029FC24 { f_8029fc24(n); }
                        else                         if v_pc >= 0x8029FC74 && v_pc <= 0x8029FC74 { f_8029fc74(n); }
                        else                         if v_pc >= 0x8029FCF4 && v_pc <= 0x8029FD84 { f_8029fcf4(n); }
                        else                         if v_pc >= 0x8029FD8C && v_pc <= 0x8029FE2C { f_8029fd8c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029FE30 && v_pc <= 0x8029FEC4 { f_8029fe30(n); }
                        else                         if v_pc >= 0x8029FEDC && v_pc <= 0x8029FEDC { f_8029fedc(n); }
                        else                         if v_pc >= 0x8029FF2C && v_pc <= 0x8029FF2C { f_8029ff2c(n); }
                        else                         if v_pc >= 0x8029FFA0 && v_pc <= 0x8029FFFC { f_8029ffa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8029E008 || nxt > 0x8029FFFC { return; }
    }
}

pub fn f_8029e008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E008 => {
                cyc += 7;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[7] as u32) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[9] = n.r[16];
                n.r[10] = n.r[17];
                cur_pc = 0x8029E020;
            }
            0x8029E020 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DFC8; return;
                } else {
                    cur_pc = 0x8029E028;
                }
            }
            0x8029E028 => {
                cyc += 7;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[12] & n.r[11];
                n.r[12] = ((n.r[12] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E020; return; }
                    cur_pc = 0x8029E020;
                } else {
                    cur_pc = 0x8029E044;
                }
            }
            0x8029E044 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E020; return; }
                    cur_pc = 0x8029E020;
                } else {
                    cur_pc = 0x8029E050;
                }
            }
            0x8029E050 => {
                cyc += 7;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[5] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[13] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E020; return; }
                    cur_pc = 0x8029E020;
                } else {
                    cur_pc = 0x8029E06C;
                }
            }
            0x8029E06C => {
                cyc += 16;
                n.w32(n.r[3] as u32, n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e0ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E0AC => {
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
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x8029E12C;
            }
            0x8029E12C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803B0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x35F8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029E150; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E150 => {
                cyc += 4;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029E17C;
                } else {
                    cur_pc = 0x8029E160;
                }
            }
            0x8029E160 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x10)) as i8 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E174;
                } else {
                    cur_pc = 0x8029E16C;
                }
            }
            0x8029E16C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E174u64;
                n.cycles = cyc; n.pc = 0x8029E21C; return;
            }
            0x8029E174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E150; return; }
                    cur_pc = 0x8029E150;
                } else {
                    cur_pc = 0x8029E17C;
                }
            }
            0x8029E17C => {
                cyc += 33;
                n.fpu_ldc1(20, n.r[29] as u32);
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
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
                n.cycles = cyc; n.pc = 0x8029E1FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e1fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E1FC => {
                cyc += 8;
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
            0x8029E21C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7440)) as i32 as i64 as u64;
                n.r[11] = 0xCu64;
                cur_pc = 0x8029E238;
            }
            0x8029E238 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E270; return;
                } else {
                    cur_pc = 0x8029E240;
                }
            }
            0x8029E240 => {
                cyc += 4;
                n.r[12] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[9];
                if b_taken {
                    cur_pc = 0x8029E268;
                } else {
                    cur_pc = 0x8029E250;
                }
            }
            0x8029E250 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E268;
                } else {
                    cur_pc = 0x8029E25C;
                }
            }
            0x8029E25C => {
                cyc += 4;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x7)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x7), n.r[12] as u8);
                cur_pc = 0x8029E268;
            }
            0x8029E268 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E238; return; }
                    cur_pc = 0x8029E238;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E270; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E270 => {
                cyc += 19;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(30, (n.r[8] as u32).wrapping_add(0x4));
                n.r[12] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x6)) as u64;
                n.r[1] = 0x43960000u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[14] as u32);
                n.fpu_w(32, 4, 4);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 6, 2, 30);
                n.fpu_s(0, 6, 6, 4);
                n.r[31] = 0xFFFFFFFF8029E2BCu64;
                n.fpu_s(3, 6, 6, 8);
                n.cycles = cyc; n.pc = 0x8029F1BC; return;
            }
            0x8029E2BC => {
                cyc += 12;
                n.r[2] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[20] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.multu(n.r[20] as u32, n.r[10] as u32);
                n.r[19] = n.r8((n.r[11] as u32).wrapping_add(0x3)) as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[3] = n.lo;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029E2E8;
            }
            0x8029E2E8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E41C; return;
                } else {
                    cur_pc = 0x8029E2F0;
                }
            }
            0x8029E2F0 => {
                cyc += 5;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[3] as u32) as u64;
                n.r[31] = 0xFFFFFFFF8029E304u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029E4E4; return;
            }
            0x8029E304 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8029E314;
                } else {
                    cur_pc = 0x8029E30C;
                }
            }
            0x8029E30C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E314u64;
                n.cycles = cyc; n.pc = 0x8029E47C; return;
            }
            0x8029E314 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                n.r[21] = n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E338; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E31C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e31c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E31C => {
                cyc += 3;
                n.r[14] = n.r16(n.r[20] as u32) as u64;
                n.r[31] = 0xFFFFFFFF8029E328u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029E4E4; return;
            }
            0x8029E328 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8029E338;
                } else {
                    cur_pc = 0x8029E330;
                }
            }
            0x8029E330 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E338u64;
                n.cycles = cyc; n.pc = 0x8029E47C; return;
            }
            0x8029E338 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8(n.r[4] as u32) as u64;
                n.r[5] = n.r8(n.r[11] as u32) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                cur_pc = 0x8029E350;
            }
            0x8029E350 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[6] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[5];
                if b_taken {
                    cur_pc = 0x8029E364;
                } else {
                    cur_pc = 0x8029E35C;
                }
            }
            0x8029E35C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E350; return; }
                    cur_pc = 0x8029E350;
                } else {
                    cur_pc = 0x8029E364;
                }
            }
            0x8029E364 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E374;
                } else {
                    cur_pc = 0x8029E36C;
                }
            }
            0x8029E36C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r32((n.r[6] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029E378;
                } else {
                    cur_pc = 0x8029E374;
                }
            }
            0x8029E374 => {
                cyc += 2;
                n.r[4] = n.r32((n.r[6] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x8029E378;
            }
            0x8029E378 => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF803B0000u64;
                n.r[5] = 0xFFFFFFFF803B0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x35F0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x3500)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029E38C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e38c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E38C => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E2E8; return;
                } else {
                    cur_pc = 0x8029E394;
                }
            }
            0x8029E394 => {
                cyc += 3;
                n.r[7] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = n.r[7] != n.r[11];
                if b_taken {
                    cur_pc = 0x8029E414;
                } else {
                    cur_pc = 0x8029E3A0;
                }
            }
            0x8029E3A0 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[7] != n.r[8];
                if b_taken {
                    cur_pc = 0x8029E414;
                } else {
                    cur_pc = 0x8029E3AC;
                }
            }
            0x8029E3AC => {
                cyc += 4;
                n.r[7] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[19] == 0u64;
                n.w32(n.r[7] as u32, n.r[21] as u32);
                if b_taken {
                    cur_pc = 0x8029E414;
                } else {
                    cur_pc = 0x8029E3BC;
                }
            }
            0x8029E3BC => {
                cyc += 7;
                n.r[7] = n.r32((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFFFF000000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w32(n.r[7] as u32, n.r[17] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029E3D4;
            }
            0x8029E3D4 => {
                cyc += 7;
                n.r[14] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[14] & n.r[22];
                n.r[14] = ((n.r[14] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E3D4; return; }
                    cur_pc = 0x8029E3D4;
                } else {
                    cur_pc = 0x8029E3F0;
                }
            }
            0x8029E3F0 => {
                cyc += 10;
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFFA000000u64;
                n.fpu_s(2, 0, 30, 0);
                n.fpu_s(36, 0, 0, 0);
                n.r[14] = n.fpu_mfc1(0);
                n.r[14] = n.r[14] | n.r[1];
                n.w32((n.r[7] as u32).wrapping_sub(0x8), n.r[14] as u32);
                cur_pc = 0x8029E414;
            }
            0x8029E414 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E38C; return; }
                    cur_pc = 0x8029E38C;
                } else {
                    cur_pc = 0x8029E41C;
                }
            }
            0x8029E41C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7440)) as i32 as i64 as u64;
                n.r[6] = 0xCu64;
                n.cycles = cyc; n.pc = 0x8029E428; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E428 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E468;
                } else {
                    cur_pc = 0x8029E430;
                }
            }
            0x8029E430 => {
                cyc += 4;
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x6)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E460;
                } else {
                    cur_pc = 0x8029E440;
                }
            }
            0x8029E440 => {
                cyc += 4;
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = if (n.r[7] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029E460;
                } else {
                    cur_pc = 0x8029E450;
                }
            }
            0x8029E450 => {
                cyc += 3;
                n.r[7] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = n.r[7] != n.r[11];
                if b_taken {
                    cur_pc = 0x8029E460;
                } else {
                    cur_pc = 0x8029E45C;
                }
            }
            0x8029E45C => {
                cyc += 2;
                n.w8((n.r[5] as u32).wrapping_add(0x6), 0u64 as u8);
                cur_pc = 0x8029E460;
            }
            0x8029E460 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E428; return; }
                    cur_pc = 0x8029E428;
                } else {
                    cur_pc = 0x8029E468;
                }
            }
            0x8029E468 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029E47C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7440)) as i32 as i64 as u64;
                n.r[5] = 0xCu64;
                cur_pc = 0x8029E490;
            }
            0x8029E490 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E4B0; return;
                } else {
                    cur_pc = 0x8029E498;
                }
            }
            0x8029E498 => {
                cyc += 4;
                n.r[6] = n.r8((n.r[4] as u32).wrapping_add(0x6)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E4B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E4A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e4a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E4A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E490; return;
                } else {
                    cur_pc = 0x8029E4B0;
                }
            }
            0x8029E4B0 => {
                cyc += 2;
                cur_pc = 0x8029E4B4;
            }
            0x8029E4B4 => {
                cyc += 7;
                n.r[5] = 0x1u64;
                n.w32(n.r[4] as u32, n.r[11] as u32);
                n.w16((n.r[4] as u32).wrapping_add(0x4), n.r[14] as u16);
                n.w8((n.r[4] as u32).wrapping_add(0x6), n.r[5] as u8);
                n.w8((n.r[4] as u32).wrapping_add(0x7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8029E4D0u64;
                n.r[17] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A1074; return;
            }
            0x8029E4D0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = 0xFFFFFFFF80000000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029E4E4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7440)) as i32 as i64 as u64;
                n.r[5] = 0xCu64;
                n.r[17] = 0x0u64;
                cur_pc = 0x8029E4FC;
            }
            0x8029E4FC => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E548; return;
                } else {
                    cur_pc = 0x8029E504;
                }
            }
            0x8029E504 => {
                cyc += 4;
                n.r[6] = n.r8((n.r[4] as u32).wrapping_add(0x6)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E540; return;
                } else {
                    cur_pc = 0x8029E514;
                }
            }
            0x8029E514 => {
                cyc += 3;
                n.r[6] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[6] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E540; return;
                } else {
                    cur_pc = 0x8029E520;
                }
            }
            0x8029E520 => {
                cyc += 3;
                n.r[6] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E540; return;
                } else {
                    cur_pc = 0x8029E52C;
                }
            }
            0x8029E52C => {
                cyc += 5;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80000000u64;
                n.w8((n.r[4] as u32).wrapping_sub(0x9), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[4] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E548; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E540; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e540(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E540 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E4FC; return;
                } else {
                    cur_pc = 0x8029E548;
                }
            }
            0x8029E548 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029E558 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[23]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3770)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[3] as u32);
                n.r[9] = 0x20u64;
                cur_pc = 0x8029E578;
            }
            0x8029E578 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x10)) as i8 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E58C;
                } else {
                    cur_pc = 0x8029E584;
                }
            }
            0x8029E584 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E58Cu64;
                n.cycles = cyc; n.pc = 0x8029E5AC; return;
            }
            0x8029E58C => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E578; return; }
                    cur_pc = 0x8029E578;
                } else {
                    cur_pc = 0x8029E598;
                }
            }
            0x8029E598 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e5ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E5AC => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(30, (n.r[8] as u32).wrapping_add(0x4));
                n.r[1] = 0x43960000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[14] as u32);
                n.fpu_w(32, 4, 4);
                n.r[14] = n.r8(n.r[11] as u32) as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 6, 2, 30);
                n.fpu_s(0, 6, 6, 4);
                n.r[31] = 0xFFFFFFFF8029E604u64;
                n.fpu_s(3, 6, 6, 8);
                n.cycles = cyc; n.pc = 0x8029F1BC; return;
            }
            0x8029E604 => {
                cyc += 4;
                n.r[30] = n.r8((n.r[8] as u32).wrapping_add(0x15)) as u64;
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[30] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E624;
                } else {
                    cur_pc = 0x8029E614;
                }
            }
            0x8029E614 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E61Cu64;
                n.cycles = cyc; n.pc = 0x8029F110; return;
            }
            0x8029E61C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E624u64;
                n.cycles = cyc; n.pc = 0x8029F060; return;
            }
            0x8029E624 => {
                cyc += 10;
                n.r[21] = 0x14u64;
                n.mult(n.r[21] as i32, n.r[14] as i32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[18] = n.r[17] & 0x3u64;
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.r[22] = n.lo;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E658; return;
                } else {
                    cur_pc = 0x8029E64C;
                }
            }
            0x8029E64C => {
                cyc += 4;
                n.r[19] = 0x4u64;
                n.r[18] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029E658; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E658 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E71C; return;
                } else {
                    cur_pc = 0x8029E660;
                }
            }
            0x8029E660 => {
                cyc += 14;
                n.mult(n.r[10] as i32, n.r[21] as i32);
                n.r[13] = 0xFFFFFFFF803B0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x3770)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[19] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[4] = 0x8u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[20] = n.lo;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029E694;
            }
            0x8029E694 => {
                cyc += 6;
                n.r[5] = n.r64(n.r[23] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                n.w64((n.r[18] as u32).wrapping_sub(0x8), n.r[5]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029E694; return; }
                    cur_pc = 0x8029E694;
                } else {
                    cur_pc = 0x8029E6AC;
                }
            }
            0x8029E6AC => {
                cyc += 2;
                let b_taken = n.r[30] == 0u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029E6C4;
                } else {
                    cur_pc = 0x8029E6B4;
                }
            }
            0x8029E6B4 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[30] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029E6D4;
                } else {
                    cur_pc = 0x8029E6C0;
                }
            }
            0x8029E6C0 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029E6C0); return;
            }
            0x8029E6C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E6CCu64;
                n.cycles = cyc; n.pc = 0x8029EF80; return;
            }
            0x8029E6CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029E6DC;
                } else {
                    cur_pc = 0x8029E6D4;
                }
            }
            0x8029E6D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E6DCu64;
                n.cycles = cyc; n.pc = 0x8029E730; return;
            }
            0x8029E6DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E6E4u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e6e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E6E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E6ECu64;
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            0x8029E6EC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029E708;
                } else {
                    cur_pc = 0x8029E6F8;
                }
            }
            0x8029E6F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E700u64;
                n.cycles = cyc; n.pc = 0x8029DCD4; return;
            }
            0x8029E700 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029E710;
                } else {
                    cur_pc = 0x8029E708;
                }
            }
            0x8029E708 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E710u64;
                n.cycles = cyc; n.pc = 0x8029DD54; return;
            }
            0x8029E710 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E658; return;
                } else {
                    cur_pc = 0x8029E71C;
                }
            }
            0x8029E71C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E730 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[13]);
                n.r[13] = 0xFFFFFFFF803B0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x7FC0)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0x14u64;
                n.multu(n.r[13] as u32, n.r[2] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                n.r[14] = 0xFFFFFFFF803B0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7FC1)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[15]);
                n.r[15] = 0xFFFFFFFF803B0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7FC2)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[16]);
                n.r[16] = 0xFFFFFFFF803B0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7FC3)) as u64;
                n.r[13] = n.lo;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[2] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[2] as u32);
                n.r[15] = n.lo;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029E7B0;
            }
            0x8029E7B0 => {
                cyc += 5;
                n.multu(n.r[16] as u32, n.r[2] as u32);
                n.r[16] = n.lo;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029E7C4u64;
                n.cycles = cyc; n.pc = 0x8029EDEC; return;
            }
            0x8029E7C4 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E7D8; return;
                } else {
                    cur_pc = 0x8029E7CC;
                }
            }
            0x8029E7CC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029E7D8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e7d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E7D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E7E0u64;
                n.cycles = cyc; n.pc = 0x8029EB58; return;
            }
            0x8029E7E0 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E7F4;
                } else {
                    cur_pc = 0x8029E7E8;
                }
            }
            0x8029E7E8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029E7F4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029E7F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E7FCu64;
                n.cycles = cyc; n.pc = 0x8029EA48; return;
            }
            0x8029E7FC => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E810;
                } else {
                    cur_pc = 0x8029E804;
                }
            }
            0x8029E804 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029E810u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029E810 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E818u64;
                n.cycles = cyc; n.pc = 0x8029E938; return;
            }
            0x8029E818 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E82C;
                } else {
                    cur_pc = 0x8029E820;
                }
            }
            0x8029E820 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029E82Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029E82C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E834u64;
                n.cycles = cyc; n.pc = 0x8029EC68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E834 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029E848;
                } else {
                    cur_pc = 0x8029E83C;
                }
            }
            0x8029E83C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029E848u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029E848 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029E878 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3778)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                cur_pc = 0x8029E894;
            }
            0x8029E894 => {
                cyc += 14;
                n.fpu_lwc1(10, n.r[2] as u32);
                n.fpu_lwc1(12, (n.r[2] as u32).wrapping_add(0x10));
                n.r[1] = 0x3u64;
                n.fpu_s(2, 10, 10, 0);
                n.fpu_s(2, 12, 12, 2);
                n.fpu_s(0, 10, 10, 12);
                n.fpu_lwc1(12, (n.r[2] as u32).wrapping_add(0x20));
                n.fpu_s(2, 12, 12, 4);
                n.fpu_s(0, 10, 10, 12);
                n.fpu_lwc1(12, (n.r[2] as u32).wrapping_add(0x30));
                n.fpu_s(2, 12, 12, 6);
                let b_taken = n.r[3] == n.r[1];
                n.fpu_s(0, 10, 10, 12);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E8E8; return;
                } else {
                    cur_pc = 0x8029E8CC;
                }
            }
            0x8029E8CC => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E8FC; return;
                } else {
                    cur_pc = 0x8029E8D8;
                }
            }
            0x8029E8D8 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E910; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E8E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e8e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E8E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 8, 8, 10);
                if b_taken {
                    cur_pc = 0x8029E924;
                } else {
                    cur_pc = 0x8029E8E8;
                }
            }
            0x8029E8E8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_add(0x37BC));
                n.fpu_s(2, 8, 10, 12);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029E918;
                } else {
                    cur_pc = 0x8029E8FC;
                }
            }
            0x8029E8FC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_add(0x37B8));
                n.fpu_s(2, 10, 10, 12);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 8, 8, 10);
                if b_taken {
                    cur_pc = 0x8029E918;
                } else {
                    cur_pc = 0x8029E910;
                }
            }
            0x8029E910 => {
                cyc += 3;
                n.fpu_s(2, 10, 10, 30);
                n.fpu_s(0, 8, 8, 10);
                cur_pc = 0x8029E918;
            }
            0x8029E918 => {
                cyc += 3;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E894; return;
                } else {
                    cur_pc = 0x8029E924;
                }
            }
            0x8029E924 => {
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

pub fn f_8029e938(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E938 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029E998u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029E998 => {
                cyc += 5;
                n.fpu_s(36, 8, 8, 0);
                n.r[11] = n.fpu_mfc1(8);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8029E9B4;
                } else {
                    cur_pc = 0x8029E9AC;
                }
            }
            0x8029E9AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EA18; return;
                } else {
                    cur_pc = 0x8029E9B4;
                }
            }
            0x8029E9B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E9BCu64;
                n.r[3] = ((n.r[11] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029E9BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029E9C4u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029e9c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029E9C4 => {
                cyc += 22;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[7] = 0x1u64;
                cur_pc = 0x8029EA18;
            }
            0x8029EA18 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ea48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EA48 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029EAA8u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029EAA8 => {
                cyc += 5;
                n.fpu_s(36, 8, 8, 0);
                n.r[11] = n.fpu_mfc1(8);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8029EAC4;
                } else {
                    cur_pc = 0x8029EABC;
                }
            }
            0x8029EABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EB28; return;
                } else {
                    cur_pc = 0x8029EAC4;
                }
            }
            0x8029EAC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029EACCu64;
                n.r[3] = ((n.r[11] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029EACC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029EAD4u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ead4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EAD4 => {
                cyc += 22;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[7] = 0x1u64;
                cur_pc = 0x8029EB28;
            }
            0x8029EB28 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029eb58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EB58 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029EBB8u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029EBB8 => {
                cyc += 5;
                n.fpu_s(36, 8, 8, 0);
                n.r[11] = n.fpu_mfc1(8);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8029EBD4;
                } else {
                    cur_pc = 0x8029EBCC;
                }
            }
            0x8029EBCC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EC38; return;
                } else {
                    cur_pc = 0x8029EBD4;
                }
            }
            0x8029EBD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029EBDCu64;
                n.r[3] = ((n.r[11] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029EBDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029EBE4u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ebe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EBE4 => {
                cyc += 22;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[7] = 0x1u64;
                cur_pc = 0x8029EC38;
            }
            0x8029EC38 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ec68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EC68 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[19]);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029ECC4u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029ECC4 => {
                cyc += 15;
                n.fpu_s(36, 8, 8, 0);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[11] = n.fpu_mfc1(8);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029ED00u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ed00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029ED00 => {
                cyc += 15;
                n.fpu_s(36, 8, 8, 0);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[12] = n.fpu_mfc1(8);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029ED3Cu64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029ED3C => {
                cyc += 4;
                n.fpu_s(36, 8, 8, 0);
                n.r[19] = n.fpu_mfc1(8);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ED64; return;
                } else {
                    cur_pc = 0x8029ED4C;
                }
            }
            0x8029ED4C => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ED64; return;
                } else {
                    cur_pc = 0x8029ED54;
                }
            }
            0x8029ED54 => {
                cyc += 2;
                let b_taken = n.r[19] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ED64; return;
                } else {
                    cur_pc = 0x8029ED5C;
                }
            }
            0x8029ED5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EDC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029ED64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ed64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029ED64 => {
                cyc += 24;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.r[11] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 16) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), n.r[19] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[7] = 0x1u64;
                cur_pc = 0x8029EDC0;
            }
            0x8029EDC0 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                cur_pc = 0x8029EDE4;
            }
            0x8029EDE4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029edec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EDEC => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[19]);
                n.r[7] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[8] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[9] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029EE48u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029EE48 => {
                cyc += 15;
                n.fpu_s(36, 8, 8, 0);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[11] = n.fpu_mfc1(8);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029EE84u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ee84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EE84 => {
                cyc += 15;
                n.fpu_s(36, 8, 8, 0);
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[16] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[12] = n.fpu_mfc1(8);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF8029EEC0u64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            0x8029EEC0 => {
                cyc += 5;
                n.fpu_s(36, 8, 8, 0);
                n.r[1] = 0x100u64;
                n.r[19] = n.fpu_mfc1(8);
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EEEC; return;
                } else {
                    cur_pc = 0x8029EED4;
                }
            }
            0x8029EED4 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EEEC; return;
                } else {
                    cur_pc = 0x8029EEDC;
                }
            }
            0x8029EEDC => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EEEC; return;
                } else {
                    cur_pc = 0x8029EEE4;
                }
            }
            0x8029EEE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029EF54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029EEEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029eeec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EEEC => {
                cyc += 27;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 8) as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 8) as i64 as u64;
                n.r[19] = ((n.r[19] as i32) >> 8) as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32(n.r[18] as u32, n.r[11] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[19] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[7] = 0x1u64;
                cur_pc = 0x8029EF54;
            }
            0x8029EF54 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                cur_pc = 0x8029EF6C;
            }
            0x8029EF6C => {
                cyc += 5;
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ef80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029EF80 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[30]);
                n.r[4] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[19] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[19] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[19] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[19] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029EFA8u64;
                n.r[9] = n.r16((n.r[19] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F760; return;
            }
            0x8029EFA8 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029EFBC;
                } else {
                    cur_pc = 0x8029EFB0;
                }
            }
            0x8029EFB0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029EFBCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029EFBC => {
                cyc += 3;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029EFC8u64;
                n.r[5] = n.r16((n.r[19] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F608; return;
            }
            0x8029EFC8 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029EFDC;
                } else {
                    cur_pc = 0x8029EFD0;
                }
            }
            0x8029EFD0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029EFDCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029EFDC => {
                cyc += 3;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029EFE8u64;
                n.r[5] = n.r16((n.r[19] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F560; return;
            }
            0x8029EFE8 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029EFFC;
                } else {
                    cur_pc = 0x8029EFF0;
                }
            }
            0x8029EFF0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029EFFCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029EFFC => {
                cyc += 3;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029F008u64;
                n.r[5] = n.r16((n.r[19] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F4B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F008 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029F01C;
                } else {
                    cur_pc = 0x8029F010;
                }
            }
            0x8029F010 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029F01Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029F01C => {
                cyc += 7;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[19] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[19] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[19] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[19] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029F038u64;
                n.r[9] = n.r16((n.r[19] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F3D0; return;
            }
            0x8029F038 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x8029F04C;
                } else {
                    cur_pc = 0x8029F040;
                }
            }
            0x8029F040 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803B0000u64;
                n.r[31] = 0xFFFFFFFF8029F04Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x8029F04C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F060 => {
                cyc += 3;
                n.fpu_s(2, 8, 30, 30);
                n.r[1] = 0xFFFFFFFF803B0000u64;
                cur_pc = 0x8029F068;
            }
            0x8029F068 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[3] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x37B8));
                n.fpu_s(2, 8, 8, 30);
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.r[2] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x37BC));
                if b_taken {
                    cur_pc = 0x8029F0A0;
                } else {
                    cur_pc = 0x8029F094;
                }
            }
            0x8029F094 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC0), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F0AC; return;
                } else {
                    cur_pc = 0x8029F0A0;
                }
            }
            0x8029F0A0 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC0), n.r[3] as u8);
                n.cycles = cyc; n.pc = 0x8029F0AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f0ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F0AC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC1), n.r[10] as u8);
                n.r[3] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                if b_taken {
                    cur_pc = 0x8029F0CC;
                } else {
                    cur_pc = 0x8029F0C4;
                }
            }
            0x8029F0C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC2), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x8029F0D8;
                } else {
                    cur_pc = 0x8029F0CC;
                }
            }
            0x8029F0CC => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC2), n.r[3] as u8);
                cur_pc = 0x8029F0D8;
            }
            0x8029F0D8 => {
                cyc += 4;
                n.r[3] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                if b_taken {
                    cur_pc = 0x8029F0F0;
                } else {
                    cur_pc = 0x8029F0E8;
                }
            }
            0x8029F0E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC3), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x8029F0FC;
                } else {
                    cur_pc = 0x8029F0F0;
                }
            }
            0x8029F0F0 => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7FC3), n.r[3] as u8);
                cur_pc = 0x8029F0FC;
            }
            0x8029F0FC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F110 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[1] = 0x3F800000u64;
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x8));
                n.fpu_mtc1(20, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0x1u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3778)) as i32 as i64 as u64;
                let b_taken = n.r[30] != n.r[1];
                n.fpu_s(7, 10, 8, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F1A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F148; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f148(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F148 => {
                cyc += 24;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.fpu_swc1(10, n.r[2] as u32);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_add(0x8));
                n.fpu_s(2, 14, 8, 12);
                n.fpu_swc1(16, (n.r[2] as u32).wrapping_add(0xC));
                n.fpu_swc1(16, (n.r[2] as u32).wrapping_add(0x18));
                n.fpu_swc1(20, (n.r[2] as u32).wrapping_add(0x1C));
                n.fpu_swc1(8, (n.r[2] as u32).wrapping_add(0x28));
                n.fpu_swc1(16, (n.r[2] as u32).wrapping_add(0x2C));
                n.fpu_swc1(8, (n.r[2] as u32).wrapping_add(0x30));
                n.fpu_swc1(14, (n.r[2] as u32).wrapping_add(0x4));
                n.fpu_s(1, 14, 18, 14);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_add(0x34));
                n.fpu_swc1(16, (n.r[2] as u32).wrapping_add(0x38));
                n.fpu_swc1(16, (n.r[2] as u32).wrapping_add(0x3C));
                n.fpu_swc1(14, (n.r[2] as u32).wrapping_add(0x24));
                n.fpu_s(1, 14, 12, 8);
                n.fpu_swc1(14, (n.r[2] as u32).wrapping_add(0x10));
                n.fpu_s(1, 14, 8, 18);
                n.fpu_swc1(14, (n.r[2] as u32).wrapping_add(0x14));
                n.fpu_s(1, 14, 8, 12);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(14, (n.r[2] as u32).wrapping_add(0x20));
                if b_taken {
                    cur_pc = 0x8029F1A8;
                } else {
                    cur_pc = 0x8029F1A8;
                }
            }
            0x8029F1A8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F1BC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x14)) as u64;
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                n.fpu_mtc1(8, n.r[12] as u32);
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x12)) as u64;
                n.fpu_w(32, 8, 8);
                n.fpu_s(2, 6, 6, 8);
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F2B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F1E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f1e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F1E8 => {
                cyc += 9;
                n.fpu_s(0, 30, 30, 6);
                n.fpu_s(13, 2, 30, 0);
                n.r[16] = n.fpu_mfc1(2);
                n.fpu_w(32, 10, 2);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[16] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(1, 30, 30, 10);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    cur_pc = 0x8029F20C;
                }
            }
            0x8029F20C => {
                cyc += 4;
                n.r[17] = n.r[10];
                n.divu(n.r[17] as u32, n.r[16] as u32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F220;
                } else {
                    cur_pc = 0x8029F21C;
                }
            }
            0x8029F21C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029F21C); return;
            }
            0x8029F220 => {
                cyc += 9;
                n.r[16] = n.r16((n.r[8] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[17] = n.lo;
                n.r[17] = n.lo;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0xC), n.r[16] as u16);
                n.r[1] = if (n.r[16] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8029F26C;
                } else {
                    cur_pc = 0x8029F244;
                }
            }
            0x8029F244 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x8029F26C;
                } else {
                    cur_pc = 0x8029F24C;
                }
            }
            0x8029F24C => {
                cyc += 4;
                n.fpu_mtc1(30, n.r[1] as u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                n.r[10] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029F260;
                } else {
                    cur_pc = 0x8029F25C;
                }
            }
            0x8029F25C => {
                cyc += 2;
                n.r[15] = 0x1u64;
                cur_pc = 0x8029F260;
            }
            0x8029F260 => {
                cyc += 3;
                n.r[18] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0x10), n.r[18] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    cur_pc = 0x8029F26C;
                }
            }
            0x8029F26C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F280; return;
                } else {
                    cur_pc = 0x8029F274;
                }
            }
            0x8029F274 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F2A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F27C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f27c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F27C => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029F27C); return;
            }
            0x8029F280 => {
                cyc += 6;
                n.r[16] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.divu(n.r[10] as u32, n.r[16] as u32);
                n.r[10] = n.lo;
                n.r[10] = n.hi;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F29C;
                } else {
                    cur_pc = 0x8029F298;
                }
            }
            0x8029F298 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029F298); return;
            }
            0x8029F29C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    cur_pc = 0x8029F2A4;
                }
            }
            0x8029F2A4 => {
                cyc += 5;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(30, n.r[1] as u32);
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    cur_pc = 0x8029F2B8;
                }
            }
            0x8029F2B8 => {
                cyc += 6;
                n.fpu_s(1, 30, 30, 6);
                n.fpu_mtc1(2, 0u32);
                n.fpu_s(62, 0, 30, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029F2F8;
                } else {
                    cur_pc = 0x8029F2D0;
                }
            }
            0x8029F2D0 => {
                cyc += 11;
                n.fpu_s(13, 2, 30, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(1, 2, 2, 10);
                n.fpu_s(1, 30, 30, 2);
                n.fpu_s(36, 2, 2, 0);
                n.r[16] = n.fpu_mfc1(2);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029F2F8;
            }
            0x8029F2F8 => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F300; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f300(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F300 => {
                cyc += 10;
                n.r[17] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.divu(n.r[17] as u32, n.r[14] as u32);
                n.r[17] = n.lo;
                n.r[17] = n.lo;
                n.r[16] = n.r16((n.r[8] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[17] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F32C;
                } else {
                    cur_pc = 0x8029F328;
                }
            }
            0x8029F328 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029F328); return;
            }
            0x8029F32C => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[8] as u32).wrapping_add(0xC), n.r[16] as u16);
                if b_taken {
                    cur_pc = 0x8029F364;
                } else {
                    cur_pc = 0x8029F338;
                }
            }
            0x8029F338 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029F364;
                } else {
                    cur_pc = 0x8029F344;
                }
            }
            0x8029F344 => {
                cyc += 4;
                n.fpu_mtc1(30, 0u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                n.r[10] = 0x0u64;
                if b_taken {
                    cur_pc = 0x8029F358;
                } else {
                    cur_pc = 0x8029F354;
                }
            }
            0x8029F354 => {
                cyc += 2;
                n.r[15] = 0x0u64;
                cur_pc = 0x8029F358;
            }
            0x8029F358 => {
                cyc += 3;
                n.r[18] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0x10), n.r[18] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3B4; return;
                } else {
                    cur_pc = 0x8029F364;
                }
            }
            0x8029F364 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F378; return;
                } else {
                    cur_pc = 0x8029F36C;
                }
            }
            0x8029F36C => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F3A8; return;
                } else {
                    cur_pc = 0x8029F374;
                }
            }
            0x8029F374 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029F374); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f378(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F378 => {
                cyc += 7;
                n.r[16] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.divu(n.r[10] as u32, n.r[16] as u32);
                n.r[10] = n.lo;
                n.r[10] = n.hi;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F398;
                } else {
                    cur_pc = 0x8029F394;
                }
            }
            0x8029F394 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029F394); return;
            }
            0x8029F398 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8029F3B4;
                } else {
                    cur_pc = 0x8029F3A0;
                }
            }
            0x8029F3A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[16] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029F3B4;
                } else {
                    cur_pc = 0x8029F3A8;
                }
            }
            0x8029F3A8 => {
                cyc += 4;
                n.fpu_mtc1(30, 0u32);
                n.r[15] = 0x0u64;
                n.r[10] = 0x0u64;
                cur_pc = 0x8029F3B4;
            }
            0x8029F3B4 => {
                cyc += 7;
                n.w8((n.r[8] as u32).wrapping_add(0x11), n.r[15] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x13), n.r[10] as u8);
                n.fpu_swc1(30, (n.r[8] as u32).wrapping_add(0x4));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F3D0 => {
                cyc += 8;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[7] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[8] as u32);
                n.fpu_w(32, 2, 2);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8029F3EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f3ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F3EC => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 4, 4);
                n.fpu_s(2, 2, 2, 30);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[18]);
                n.fpu_s(2, 4, 4, 30);
                n.fpu_w(32, 6, 6);
                n.fpu_s(36, 2, 2, 0);
                n.fpu_s(2, 6, 6, 30);
                n.r[7] = n.fpu_mfc1(2);
                n.fpu_s(36, 4, 4, 0);
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_s(36, 6, 6, 0);
                n.r[8] = n.fpu_mfc1(4);
                n.r[9] = n.fpu_mfc1(6);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[7] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F44C; return;
                } else {
                    cur_pc = 0x8029F434;
                }
            }
            0x8029F434 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F44C; return;
                } else {
                    cur_pc = 0x8029F43C;
                }
            }
            0x8029F43C => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F44C; return;
                } else {
                    cur_pc = 0x8029F444;
                }
            }
            0x8029F444 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F4A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F44C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f44c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F44C => {
                cyc += 23;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), n.r[7] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                cur_pc = 0x8029F4A4;
            }
            0x8029F4A4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F4B8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.r[31] = 0xFFFFFFFF8029F4D4u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[18]);
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            0x8029F4D4 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F4E4;
                } else {
                    cur_pc = 0x8029F4DC;
                }
            }
            0x8029F4DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F544; return;
                } else {
                    cur_pc = 0x8029F4E4;
                }
            }
            0x8029F4E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F4ECu64;
                n.r[3] = ((n.r[12] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029F4EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F4F4u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f4f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F4F4 => {
                cyc += 21;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                cur_pc = 0x8029F544;
            }
            0x8029F544 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F560 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.r[31] = 0xFFFFFFFF8029F57Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[18]);
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            0x8029F57C => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F58C;
                } else {
                    cur_pc = 0x8029F584;
                }
            }
            0x8029F584 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F5EC; return;
                } else {
                    cur_pc = 0x8029F58C;
                }
            }
            0x8029F58C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F594u64;
                n.r[3] = ((n.r[12] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029F594 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F59Cu64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f59c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F59C => {
                cyc += 21;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), n.r[13] as u32);
                cur_pc = 0x8029F5EC;
            }
            0x8029F5EC => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F608 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.r[31] = 0xFFFFFFFF8029F624u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[18]);
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            0x8029F624 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8029F634;
                } else {
                    cur_pc = 0x8029F62C;
                }
            }
            0x8029F62C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F694; return;
                } else {
                    cur_pc = 0x8029F634;
                }
            }
            0x8029F634 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F63Cu64;
                n.r[3] = ((n.r[12] as u32) >> 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x8029F63C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029F644u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F644 => {
                cyc += 21;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32((n.r[18] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[18] as u32, n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                cur_pc = 0x8029F694;
            }
            0x8029F694 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F6B0 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x2790));
                n.fpu_mtc1(2, n.r[4] as u32);
                n.fpu_mtc1(4, n.r[5] as u32);
                n.r[1] = 0x45000000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFC5000000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_mtc1(14, n.r[1] as u32);
                n.r[1] = 0x41800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x8029F6DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f6dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F6DC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 4);
                n.fpu_mtc1(8, 0u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_s(3, 2, 2, 6);
                n.fpu_s(3, 4, 4, 6);
                n.fpu_s(1, 4, 4, 2);
                n.fpu_s(60, 0, 4, 14);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029F70C;
                } else {
                    cur_pc = 0x8029F704;
                }
            }
            0x8029F704 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 4, 4, 10);
                if b_taken {
                    cur_pc = 0x8029F71C;
                } else {
                    cur_pc = 0x8029F70C;
                }
            }
            0x8029F70C => {
                cyc += 3;
                n.fpu_s(62, 0, 4, 12);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029F71C;
                } else {
                    cur_pc = 0x8029F718;
                }
            }
            0x8029F718 => {
                cyc += 2;
                n.fpu_s(1, 4, 4, 10);
                cur_pc = 0x8029F71C;
            }
            0x8029F71C => {
                cyc += 5;
                n.fpu_s(2, 4, 4, 30);
                n.fpu_s(0, 4, 4, 2);
                n.fpu_s(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029F734;
                } else {
                    cur_pc = 0x8029F730;
                }
            }
            0x8029F730 => {
                cyc += 2;
                n.fpu_s(0, 4, 4, 10);
                cur_pc = 0x8029F734;
            }
            0x8029F734 => {
                cyc += 3;
                n.fpu_s(62, 0, 4, 10);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029F744;
                } else {
                    cur_pc = 0x8029F740;
                }
            }
            0x8029F740 => {
                cyc += 2;
                n.fpu_s(1, 4, 4, 10);
                cur_pc = 0x8029F744;
            }
            0x8029F744 => {
                cyc += 7;
                n.fpu_s(2, 4, 4, 6);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(36, 4, 4, 0);
                n.r[12] = n.fpu_mfc1(4);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F760 => {
                cyc += 8;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_w(32, 0, 0);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[9] as u32);
                cur_pc = 0x8029F77C;
            }
            0x8029F77C => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0x100u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 30);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[18]);
                n.fpu_s(2, 2, 2, 30);
                n.fpu_w(32, 4, 4);
                n.fpu_s(36, 0, 0, 0);
                n.fpu_s(2, 4, 4, 30);
                n.r[7] = n.fpu_mfc1(0);
                n.fpu_s(36, 2, 2, 0);
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_s(36, 4, 4, 0);
                n.r[8] = n.fpu_mfc1(2);
                n.r[9] = n.fpu_mfc1(4);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[7] != n.r[1];
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F7E4; return;
                } else {
                    cur_pc = 0x8029F7C8;
                }
            }
            0x8029F7C8 => {
                cyc += 3;
                n.r[1] = 0x100u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F7E4; return;
                } else {
                    cur_pc = 0x8029F7D4;
                }
            }
            0x8029F7D4 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F7E4; return;
                } else {
                    cur_pc = 0x8029F7DC;
                }
            }
            0x8029F7DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F848; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F7E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f7e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F7E4 => {
                cyc += 26;
                n.r[18] = 0xFFFFFFFF803B0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x3730)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[8] = ((n.r[8] as i32) >> 8) as i64 as u64;
                n.r[9] = ((n.r[9] as i32) >> 8) as i64 as u64;
                n.r[4] = 0x10000u64;
                n.w32(n.r[18] as u32, n.r[7] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[18] as u32).wrapping_add(0x3C), n.r[4] as u32);
                cur_pc = 0x8029F848;
            }
            0x8029F848 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029F85C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_mtc1(0, 0u32);
                n.r[16] = 0x20u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[10];
                n.r[13] = 0x0u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[17] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029F888; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f888(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F888 => {
                cyc += 16;
                n.r[12] = n.r16(n.r[11] as u32) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[8] as u32).wrapping_add(0x4));
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.w16((n.r[8] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w16((n.r[8] as u32).wrapping_add(0xE), 0u64 as u16);
                n.w8((n.r[8] as u32).wrapping_add(0x10), n.r[13] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x11), n.r[14] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x12), n.r[15] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x13), 0u64 as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x14), 0u64 as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x15), n.r[17] as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029F888; return; }
                    cur_pc = 0x8029F888;
                } else {
                    cur_pc = 0x8029F8C8;
                }
            }
            0x8029F8C8 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[16] = 0x1u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029F8E4;
            }
            0x8029F8E4 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    cur_pc = 0x8029F90C;
                } else {
                    cur_pc = 0x8029F8EC;
                }
            }
            0x8029F8EC => {
                cyc += 8;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x4), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029F8E4; return; }
                    cur_pc = 0x8029F8E4;
                } else {
                    cur_pc = 0x8029F90C;
                }
            }
            0x8029F90C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F9C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029F914; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f914(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F914 => {
                cyc += 33;
                n.w16(n.r[3] as u32, n.r[16] as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x2), 0u64 as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x4), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x8), 0u64 as u16);
                n.w16((n.r[3] as u32).wrapping_add(0xA), n.r[16] as u16);
                n.w32((n.r[3] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x10), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x14), n.r[16] as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x16), 0u64 as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x18), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x1C), 0u64 as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x1E), n.r[16] as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x3C), 0u32);
                n.w16(n.r[4] as u32, n.r[16] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x2), 0u64 as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x4), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x8), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0xA), n.r[16] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x10), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x14), n.r[16] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x16), 0u64 as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x18), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x1C), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x1E), n.r[16] as u16);
                n.cycles = cyc; n.pc = 0x8029F994; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029f994(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F994 => {
                cyc += 12;
                n.w32((n.r[4] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x3C), 0u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029F90C; return;
                } else {
                    cur_pc = 0x8029F9C4;
                }
            }
            0x8029F9C4 => {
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

pub fn f_8029f9d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029F9D4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.r[10] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[10] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[7]);
                n.r[8] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.r[2] = n.lo;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                n.mult(n.r[3] as i32, n.r[10] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[24]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x67C0)) as i32 as i64 as u64;
                n.r[7] = 0x2u64;
                n.w8(n.r[8] as u32, n.r[7] as u8);
                n.r[7] = 0x1u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[7] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x2), n.r[7] as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029FA54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fa54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FA54 => {
                cyc += 16;
                n.r[3] = n.lo;
                n.r[21] = 0x14u64;
                n.r[12] = n.r8(n.r[10] as u32) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.mult(n.r[21] as i32, n.r[12] as i32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[18] = n.r[17] & 0x3u64;
                n.r[24] = 0x0u64;
                n.r[11] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[22] = n.lo;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x8029FAA0;
                } else {
                    cur_pc = 0x8029FA94;
                }
            }
            0x8029FA94 => {
                cyc += 4;
                n.r[19] = 0x4u64;
                n.r[18] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029FAA0;
            }
            0x8029FAA0 => {
                cyc += 10;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.mult(n.r[21] as i32, n.r[12] as i32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[18] = n.r[20] & 0x3u64;
                n.r[21] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[23] = n.lo;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x8029FAD4;
                } else {
                    cur_pc = 0x8029FAC8;
                }
            }
            0x8029FAC8 => {
                cyc += 4;
                n.r[19] = 0x4u64;
                n.r[18] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029FAD4;
            }
            0x8029FAD4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FBC0; return;
                } else {
                    cur_pc = 0x8029FADC;
                }
            }
            0x8029FADC => {
                cyc += 4;
                n.r[12] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[19] = n.r[20];
                n.r[15] = n.r[21];
                cur_pc = 0x8029FAE8;
            }
            0x8029FAE8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FBB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029FAF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029faf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FAF0 => {
                cyc += 3;
                n.r[13] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    cur_pc = 0x8029FB08;
                } else {
                    cur_pc = 0x8029FAFC;
                }
            }
            0x8029FAFC => {
                cyc += 3;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FAE8; return;
                } else {
                    cur_pc = 0x8029FB08;
                }
            }
            0x8029FB08 => {
                cyc += 8;
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[13] as u32);
                n.r[12] = n.r8((n.r[2] as u32).wrapping_add(0x15)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8029FB48;
                } else {
                    cur_pc = 0x8029FB28;
                }
            }
            0x8029FB28 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029FB34;
                } else {
                    cur_pc = 0x8029FB30;
                }
            }
            0x8029FB30 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029FB30); return;
            }
            0x8029FB34 => {
                cyc += 3;
                n.r[12] = n.r[2];
                n.r[31] = 0xFFFFFFFF8029FB40u64;
                n.r[13] = n.r[17];
                n.cycles = cyc; n.pc = 0x8029FFA0; return;
            }
            0x8029FB40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029FB68;
                } else {
                    cur_pc = 0x8029FB48;
                }
            }
            0x8029FB48 => {
                cyc += 8;
                n.r[12] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[13] = 0x14u64;
                n.fpu_lwc1(30, (n.r[2] as u32).wrapping_add(0x4));
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[13] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029FB68u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0118; return;
            }
            0x8029FB68 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[3] as u32).wrapping_add(0x15)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FB94; return;
                } else {
                    cur_pc = 0x8029FB74;
                }
            }
            0x8029FB74 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FB80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029FB7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fb7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FB7C => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029FB7C); return;
            }
            0x8029FB80 => {
                cyc += 3;
                n.r[12] = n.r[3];
                n.r[31] = 0xFFFFFFFF8029FB8Cu64;
                n.r[13] = n.r[19];
                n.cycles = cyc; n.pc = 0x8029FFA0; return;
            }
            0x8029FB8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029FBB4;
                } else {
                    cur_pc = 0x8029FB94;
                }
            }
            0x8029FB94 => {
                cyc += 8;
                n.r[12] = n.r8((n.r[3] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[13] = 0x14u64;
                n.fpu_lwc1(30, (n.r[3] as u32).wrapping_add(0x4));
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[13] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029FBB4u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0118; return;
            }
            0x8029FBB4 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FAD4; return;
                } else {
                    cur_pc = 0x8029FBC0;
                }
            }
            0x8029FBC0 => {
                cyc += 18;
                n.w8((n.r[8] as u32).wrapping_add(0x3), n.r[24] as u8);
                n.r[6] = 0x2E8u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.fpu_mtc1(0, 0u32);
                n.r[8] = 0xFFFFFFFF803B0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x37C0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[6] as u32).wrapping_add(0x10), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x11), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x12), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x15), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x13), 0u64 as u8);
                n.w32(n.r[6] as u32, n.r[8] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x67C0)) as i32 as i64 as u64;
                n.r[10] = 0x1800u64;
                n.fpu_swc1(0, (n.r[6] as u32).wrapping_add(0x4));
                cur_pc = 0x8029FC04;
            }
            0x8029FC04 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FC24; return;
                } else {
                    cur_pc = 0x8029FC0C;
                }
            }
            0x8029FC0C => {
                cyc += 6;
                n.r[11] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[8] as u32).wrapping_sub(0x8), n.r[11]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029FC04; return; }
                    cur_pc = 0x8029FC04;
                } else {
                    n.cycles = cyc; n.pc = 0x8029FC24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fc24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FC24 => {
                cyc += 20;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fc74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FC74 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.r[10] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[10] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[7]);
                n.r[8] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.r[2] = n.lo;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                n.mult(n.r[3] as i32, n.r[10] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[24]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x67C0)) as i32 as i64 as u64;
                n.r[7] = 0x2u64;
                n.w8(n.r[8] as u32, n.r[7] as u8);
                n.r[7] = 0x1u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[7] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x2), n.r[7] as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029FCF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fcf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FCF4 => {
                cyc += 16;
                n.r[3] = n.lo;
                n.r[21] = 0x14u64;
                n.r[12] = n.r8(n.r[10] as u32) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.mult(n.r[21] as i32, n.r[12] as i32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[18] = n.r[17] & 0x3u64;
                n.r[24] = 0x0u64;
                n.r[11] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[22] = n.lo;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x8029FD40;
                } else {
                    cur_pc = 0x8029FD34;
                }
            }
            0x8029FD34 => {
                cyc += 4;
                n.r[19] = 0x4u64;
                n.r[18] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029FD40;
            }
            0x8029FD40 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FDC0; return;
                } else {
                    cur_pc = 0x8029FD48;
                }
            }
            0x8029FD48 => {
                cyc += 9;
                n.r[12] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x8), n.r[12] as u32);
                n.r[13] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[13] as u32);
                n.r[12] = n.r8((n.r[2] as u32).wrapping_add(0x15)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FD8C; return;
                } else {
                    cur_pc = 0x8029FD6C;
                }
            }
            0x8029FD6C => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029FD78;
                } else {
                    cur_pc = 0x8029FD74;
                }
            }
            0x8029FD74 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029FD74); return;
            }
            0x8029FD78 => {
                cyc += 3;
                n.r[12] = n.r[2];
                n.r[31] = 0xFFFFFFFF8029FD84u64;
                n.r[13] = n.r[17];
                n.cycles = cyc; n.pc = 0x8029FFA0; return;
            }
            0x8029FD84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FDAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029FD8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fd8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FD8C => {
                cyc += 8;
                n.r[12] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[13] = 0x14u64;
                n.fpu_lwc1(30, (n.r[2] as u32).wrapping_add(0x4));
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[13] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029FDACu64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0118; return;
            }
            0x8029FDAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029FDB4u64;
                n.cycles = cyc; n.pc = 0x8029FF2C; return;
            }
            0x8029FDB4 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FD40; return;
                } else {
                    cur_pc = 0x8029FDC0;
                }
            }
            0x8029FDC0 => {
                cyc += 11;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.r[21] = 0x14u64;
                n.mult(n.r[21] as i32, n.r[12] as i32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[18] = n.r[17] & 0x3u64;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[22] = n.lo;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x8029FDF8;
                } else {
                    cur_pc = 0x8029FDEC;
                }
            }
            0x8029FDEC => {
                cyc += 4;
                n.r[19] = 0x4u64;
                n.r[18] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029FDF8;
            }
            0x8029FDF8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FE78; return;
                } else {
                    cur_pc = 0x8029FE00;
                }
            }
            0x8029FE00 => {
                cyc += 9;
                n.r[12] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x8), n.r[12] as u32);
                n.r[13] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[13] as u32);
                n.r[12] = n.r8((n.r[3] as u32).wrapping_add(0x15)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FE44; return;
                } else {
                    cur_pc = 0x8029FE24;
                }
            }
            0x8029FE24 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FE30; return;
                } else {
                    cur_pc = 0x8029FE2C;
                }
            }
            0x8029FE2C => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x8029FE2C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fe30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FE30 => {
                cyc += 3;
                n.r[12] = n.r[3];
                n.r[31] = 0xFFFFFFFF8029FE3Cu64;
                n.r[13] = n.r[17];
                n.cycles = cyc; n.pc = 0x8029FFA0; return;
            }
            0x8029FE3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029FE64;
                } else {
                    cur_pc = 0x8029FE44;
                }
            }
            0x8029FE44 => {
                cyc += 8;
                n.r[12] = n.r8((n.r[3] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[13] = 0x14u64;
                n.fpu_lwc1(30, (n.r[3] as u32).wrapping_add(0x4));
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[13] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029FE64u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0118; return;
            }
            0x8029FE64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029FE6Cu64;
                n.cycles = cyc; n.pc = 0x8029FF2C; return;
            }
            0x8029FE6C => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FDF8; return;
                } else {
                    cur_pc = 0x8029FE78;
                }
            }
            0x8029FE78 => {
                cyc += 18;
                n.w8((n.r[8] as u32).wrapping_add(0x3), n.r[24] as u8);
                n.r[6] = 0x2D0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.fpu_mtc1(0, 0u32);
                n.r[8] = 0xFFFFFFFF803B0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4FC0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803B0000u64;
                n.w8((n.r[6] as u32).wrapping_add(0x10), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x11), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x12), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x15), n.r[7] as u8);
                n.w8((n.r[6] as u32).wrapping_add(0x13), 0u64 as u8);
                n.w32(n.r[6] as u32, n.r[8] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x67C0)) as i32 as i64 as u64;
                n.r[10] = 0x1800u64;
                n.fpu_swc1(0, (n.r[6] as u32).wrapping_add(0x4));
                cur_pc = 0x8029FEBC;
            }
            0x8029FEBC => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029FEDC; return;
                } else {
                    cur_pc = 0x8029FEC4;
                }
            }
            0x8029FEC4 => {
                cyc += 6;
                n.r[11] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[8] as u32).wrapping_sub(0x8), n.r[11]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029FEBC; return; }
                    cur_pc = 0x8029FEBC;
                } else {
                    n.cycles = cyc; n.pc = 0x8029FEDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029fedc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FEDC => {
                cyc += 20;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ff2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FF2C => {
                cyc += 29;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x14)) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x14), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x26)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x12), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x24)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x10), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x22)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0xE), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x20)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0xC), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x1E)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0xA), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x1C)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x8), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x6), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x18)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x4), n.r[2] as u16);
                n.r[2] = n.r16((n.r[9] as u32).wrapping_sub(0x16)) as i16 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x2), n.r[2] as u16);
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

pub fn f_8029ffa0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029FFA0 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[30]);
                n.r[8] = n.r[12];
                n.r[14] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[23] = n.r[9];
                n.r[30] = n.r8((n.r[8] as u32).wrapping_add(0x15)) as u64;
                n.fpu_lwc1(30, (n.r[8] as u32).wrapping_add(0x4));
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x13)) as u64;
                n.r[31] = 0xFFFFFFFF8029FFFCu64;
                n.r[14] = n.r8(n.r[14] as u32) as u64;
                n.cycles = cyc; n.pc = 0x8029F110; return;
            }
            0x8029FFFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A0004u64;
                n.cycles = cyc; n.pc = 0x8029F060; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

