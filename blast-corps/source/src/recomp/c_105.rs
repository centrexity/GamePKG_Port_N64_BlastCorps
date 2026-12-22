// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802B9018 {
            if v_pc < 0x802B8814 {
                if v_pc < 0x802B8424 {
                    if v_pc < 0x802B81F4 {
                        if v_pc >= 0x802B8028 && v_pc <= 0x802B80BC { f_802b8028(n); }
                        else                         if v_pc >= 0x802B80C4 && v_pc <= 0x802B8158 { f_802b80c4(n); }
                        else                         if v_pc >= 0x802B8168 && v_pc <= 0x802B81F0 { f_802b8168(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B81F4 && v_pc <= 0x802B8270 { f_802b81f4(n); }
                        else                         if v_pc >= 0x802B8278 && v_pc <= 0x802B8308 { f_802b8278(n); }
                        else                         if v_pc >= 0x802B831C && v_pc <= 0x802B83B0 { f_802b831c(n); }
                        else                         if v_pc >= 0x802B83B4 && v_pc <= 0x802B83F8 { f_802b83b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B85A8 {
                        if v_pc >= 0x802B8424 && v_pc <= 0x802B8424 { f_802b8424(n); }
                        else                         if v_pc >= 0x802B8480 && v_pc <= 0x802B8480 { f_802b8480(n); }
                        else                         if v_pc >= 0x802B84FC && v_pc <= 0x802B8594 { f_802b84fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B85A8 && v_pc <= 0x802B8648 { f_802b85a8(n); }
                        else                         if v_pc >= 0x802B865C && v_pc <= 0x802B86D4 { f_802b865c(n); }
                        else                         if v_pc >= 0x802B86E8 && v_pc <= 0x802B8770 { f_802b86e8(n); }
                        else                         if v_pc >= 0x802B8794 && v_pc <= 0x802B8794 { f_802b8794(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B8C18 {
                    if v_pc < 0x802B899C {
                        if v_pc >= 0x802B8814 && v_pc <= 0x802B88B4 { f_802b8814(n); }
                        else                         if v_pc >= 0x802B88C0 && v_pc <= 0x802B8904 { f_802b88c0(n); }
                        else                         if v_pc >= 0x802B8914 && v_pc <= 0x802B8994 { f_802b8914(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B899C && v_pc <= 0x802B8A30 { f_802b899c(n); }
                        else                         if v_pc >= 0x802B8A38 && v_pc <= 0x802B8A94 { f_802b8a38(n); }
                        else                         if v_pc >= 0x802B8AE4 && v_pc <= 0x802B8B64 { f_802b8ae4(n); }
                        else                         if v_pc >= 0x802B8B8C && v_pc <= 0x802B8BE4 { f_802b8b8c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B8DD8 {
                        if v_pc >= 0x802B8C18 && v_pc <= 0x802B8C8C { f_802b8c18(n); }
                        else                         if v_pc >= 0x802B8C98 && v_pc <= 0x802B8D40 { f_802b8c98(n); }
                        else                         if v_pc >= 0x802B8D48 && v_pc <= 0x802B8DCC { f_802b8d48(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B8DD8 && v_pc <= 0x802B8E58 { f_802b8dd8(n); }
                        else                         if v_pc >= 0x802B8E70 && v_pc <= 0x802B8EEC { f_802b8e70(n); }
                        else                         if v_pc >= 0x802B8F10 && v_pc <= 0x802B8F90 { f_802b8f10(n); }
                        else                         if v_pc >= 0x802B8FB8 && v_pc <= 0x802B9000 { f_802b8fb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802B97C0 {
                if v_pc < 0x802B93EC {
                    if v_pc < 0x802B91BC {
                        if v_pc >= 0x802B9018 && v_pc <= 0x802B9098 { f_802b9018(n); }
                        else                         if v_pc >= 0x802B909C && v_pc <= 0x802B9138 { f_802b909c(n); }
                        else                         if v_pc >= 0x802B9144 && v_pc <= 0x802B91B8 { f_802b9144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B91BC && v_pc <= 0x802B9230 { f_802b91bc(n); }
                        else                         if v_pc >= 0x802B9248 && v_pc <= 0x802B92EC { f_802b9248(n); }
                        else                         if v_pc >= 0x802B92F0 && v_pc <= 0x802B9350 { f_802b92f0(n); }
                        else                         if v_pc >= 0x802B9358 && v_pc <= 0x802B9378 { f_802b9358(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B95B8 {
                        if v_pc >= 0x802B93EC && v_pc <= 0x802B9404 { f_802b93ec(n); }
                        else                         if v_pc >= 0x802B9484 && v_pc <= 0x802B9504 { f_802b9484(n); }
                        else                         if v_pc >= 0x802B951C && v_pc <= 0x802B95AC { f_802b951c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B95B8 && v_pc <= 0x802B9640 { f_802b95b8(n); }
                        else                         if v_pc >= 0x802B9654 && v_pc <= 0x802B96B0 { f_802b9654(n); }
                        else                         if v_pc >= 0x802B96B8 && v_pc <= 0x802B971C { f_802b96b8(n); }
                        else                         if v_pc >= 0x802B9728 && v_pc <= 0x802B97B4 { f_802b9728(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B9BA0 {
                    if v_pc < 0x802B996C {
                        if v_pc >= 0x802B97C0 && v_pc <= 0x802B985C { f_802b97c0(n); }
                        else                         if v_pc >= 0x802B9864 && v_pc <= 0x802B98E0 { f_802b9864(n); }
                        else                         if v_pc >= 0x802B98EC && v_pc <= 0x802B9960 { f_802b98ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B996C && v_pc <= 0x802B99B4 { f_802b996c(n); }
                        else                         if v_pc >= 0x802B99E4 && v_pc <= 0x802B9A64 { f_802b99e4(n); }
                        else                         if v_pc >= 0x802B9A7C && v_pc <= 0x802B9AF8 { f_802b9a7c(n); }
                        else                         if v_pc >= 0x802B9AFC && v_pc <= 0x802B9B90 { f_802b9afc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B9DEC {
                        if v_pc >= 0x802B9BA0 && v_pc <= 0x802B9C38 { f_802b9ba0(n); }
                        else                         if v_pc >= 0x802B9C50 && v_pc <= 0x802B9C50 { f_802b9c50(n); }
                        else                         if v_pc >= 0x802B9CD0 && v_pc <= 0x802B9D2C { f_802b9cd0(n); }
                        else                         if v_pc >= 0x802B9D54 && v_pc <= 0x802B9DD4 { f_802b9d54(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B9DEC && v_pc <= 0x802B9E7C { f_802b9dec(n); }
                        else                         if v_pc >= 0x802B9E90 && v_pc <= 0x802B9F24 { f_802b9e90(n); }
                        else                         if v_pc >= 0x802B9F38 && v_pc <= 0x802B9FD4 { f_802b9f38(n); }
                        else                         if v_pc >= 0x802B9FE8 && v_pc <= 0x802B9FFC { f_802b9fe8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802B8028 || nxt > 0x802B9FFC { return; }
    }
}

pub fn f_802b8028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8028 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x8u64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8054u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B8054 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0xD4C0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x8u64;
                n.r[12] = 0x3u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8080u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B8080 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0xD4C0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x8u64;
                n.r[12] = 0x4u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B80ACu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B80AC => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B80BC;
                } else {
                    cur_pc = 0x802B80B8;
                }
            }
            0x802B80B8 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B80BC;
            }
            0x802B80BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B80C4u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b80c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B80C4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B80D8 => {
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
                cur_pc = 0x802B8158;
            }
            0x802B8158 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B81F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8168; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8168 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B81F4; return;
                } else {
                    cur_pc = 0x802B8178;
                }
            }
            0x802B8178 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B81F4; return;
                } else {
                    cur_pc = 0x802B8188;
                }
            }
            0x802B8188 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B81F4; return;
                } else {
                    cur_pc = 0x802B8194;
                }
            }
            0x802B8194 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                cur_pc = 0x802B819C;
            }
            0x802B819C => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x10E8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFE70u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x10E0)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802B81F0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802B81F0 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B81F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b81f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B81F4 => {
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
                cur_pc = 0x802B8270;
            }
            0x802B8270 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8278 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B82BC;
                } else {
                    cur_pc = 0x802B82A8;
                }
            }
            0x802B82A8 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B82CC;
                } else {
                    cur_pc = 0x802B82BC;
                }
            }
            0x802B82BC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B82CC;
            }
            0x802B82CC => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B8308u64;
                n.r[23] = 0x32C8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B8308 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B832C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B831C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b831c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B831C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B8338;
                } else {
                    cur_pc = 0x802B832C;
                }
            }
            0x802B832C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B8338;
            }
            0x802B8338 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x8u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8380u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802B8380 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B83A0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B83A0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B83B0 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802B83B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b83b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B83B4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802B83EC;
                } else {
                    cur_pc = 0x802B83C4;
                }
            }
            0x802B83C4 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B83EC;
                } else {
                    cur_pc = 0x802B83D4;
                }
            }
            0x802B83D4 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B83EC;
                } else {
                    cur_pc = 0x802B83E4;
                }
            }
            0x802B83E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26FC));
                if b_taken {
                    cur_pc = 0x802B83F8;
                } else {
                    cur_pc = 0x802B83EC;
                }
            }
            0x802B83EC => {
                cyc += 4;
                n.r[1] = 0x41300000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802B83F8;
            }
            0x802B83F8 => {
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

pub fn f_802b8424(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8424 => {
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

pub fn f_802b8480(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8480 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF2F8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B84FCu64;
                n.r[4] = 0xFEu64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b84fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B84FC => {
                cyc += 28;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xCD6), n.r[9] as u16);
                n.r[9] = 0x14u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xD1A), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xCD8), 0u64 as u16);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF2F8)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B856Cu64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B856C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B8580u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B8580 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B8594u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B8594 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B85A8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b85a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B85A8 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B85C0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B85C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B85D4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B85D4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B85E8u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B85E8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B85F8u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B85F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B860Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B860C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B8620u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B8620 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8634u64;
                n.r[3] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B8634 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8648u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B8648 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B865Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b865c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B865C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8670u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B8670 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B8684u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B8684 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B8698u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B8698 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B86ACu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B86AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B86C0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B86C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B86D4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B86D4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B86E8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b86e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B86E8 => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, 0u64 as u16);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32D)) as i32 as i64 as u64;
                n.w8(n.r[8] as u32, 0u64 as u8);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF31C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, 0u32);
                cur_pc = 0x802B871C;
            }
            0x802B871C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xFEu64;
                n.r[5] = 0x78u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802B8734u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B8734 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B873Cu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B899C; return;
            }
            0x802B873C => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF2F8)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8770u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B8770 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8794(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8794 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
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
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x802B8814; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8814 => {
                cyc += 21;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8868u64;
                n.r[21] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802B8868 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[1] = if (n.r[17] as i64) < (16001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xD18)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B8894;
                } else {
                    cur_pc = 0x802B8878;
                }
            }
            0x802B8878 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8914; return;
                } else {
                    cur_pc = 0x802B8880;
                }
            }
            0x802B8880 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B8888u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802B8888 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xD18), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8914; return;
                } else {
                    cur_pc = 0x802B8894;
                }
            }
            0x802B8894 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802B88B4;
                } else {
                    cur_pc = 0x802B889C;
                }
            }
            0x802B889C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x13u64;
                n.r[31] = 0xFFFFFFFF802B88B4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF2E8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B88B4 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFFE0C)) as i32 as i64 as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B88C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B88C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b88c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B88C0 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802B88C4;
            }
            0x802B88C4 => {
                cyc += 6;
                n.r[6] = 0x7FFFu64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xD18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B88DCu64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x802B88DC => {
                cyc += 5;
                n.r[21] = ((n.r[21] as i32) >> 5) as i64 as u64;
                n.r[6] = 0x40u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) < 0;
                n.r[1] = if (n.r[6] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B8900;
                } else {
                    cur_pc = 0x802B88F0;
                }
            }
            0x802B88F0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B8904;
                } else {
                    cur_pc = 0x802B88F8;
                }
            }
            0x802B88F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = 0x7Fu64;
                if b_taken {
                    cur_pc = 0x802B8904;
                } else {
                    cur_pc = 0x802B8900;
                }
            }
            0x802B8900 => {
                cyc += 2;
                n.r[6] = 0u64;
                cur_pc = 0x802B8904;
            }
            0x802B8904 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xD18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8914u64;
                n.r[5] = 0x4u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8914 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
                cur_pc = 0x802B8994;
            }
            0x802B8994 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b899c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B899C => {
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
                cur_pc = 0x802B89CC;
            }
            0x802B89CC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF802B89ECu64;
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.cycles = cyc; n.pc = 0x802B8D04; return;
            }
            0x802B89EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B89F4u64;
                n.cycles = cyc; n.pc = 0x802B98E0; return;
            }
            0x802B89F4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8A38; return;
                } else {
                    cur_pc = 0x802B8A1C;
                }
            }
            0x802B8A1C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B8A30u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B8A30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8A4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8A38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8a38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8A38 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B8A4Cu64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B8A4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B8A54u64;
                n.cycles = cyc; n.pc = 0x802B9B4C; return;
            }
            0x802B8A54 => {
                cyc += 3;
                n.r[2] = 0xFEu64;
                n.r[31] = 0xFFFFFFFF802B8A60u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802B8A60 => {
                cyc += 13;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF310)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[5] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF314)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[6] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF318)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8A94u64;
                n.w32(n.r[8] as u32, n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802B8C18; return;
            }
            0x802B8A94 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8ae4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8AE4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0xCD6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r64((n.r[5] as u32).wrapping_add(0x4A90));
                n.w16((n.r[1] as u32).wrapping_sub(0xCD8), n.r[4] as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xCF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[4] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w32((n.r[1] as u32).wrapping_sub(0x27F4), n.r[4] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xCE8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[4] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xCE4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w32((n.r[1] as u32).wrapping_sub(0x7FD0), n.r[4] as u32);
                cur_pc = 0x802B8B64;
            }
            0x802B8B64 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0x1000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                let b_taken = n.r[5] == n.r[1];
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0xCD4)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8BA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8B8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8b8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8B8C => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x802B8BE4;
                } else {
                    cur_pc = 0x802B8B98;
                }
            }
            0x802B8B98 => {
                cyc += 4;
                n.r[4] = 0x1000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[1] as u32).wrapping_add(0x4A98), n.r[4]);
                if b_taken {
                    cur_pc = 0x802B8BE4;
                } else {
                    cur_pc = 0x802B8BA8;
                }
            }
            0x802B8BA8 => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B8BD0;
                } else {
                    cur_pc = 0x802B8BB4;
                }
            }
            0x802B8BB4 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xCE4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B8BE4;
                } else {
                    cur_pc = 0x802B8BD0;
                }
            }
            0x802B8BD0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B8BE0u64;
                n.r[5] = 0x2000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x802B8BE0 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802B8BE4;
            }
            0x802B8BE4 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8C18 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8C98; return;
                } else {
                    cur_pc = 0x802B8C3C;
                }
            }
            0x802B8C3C => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8C98; return;
                } else {
                    cur_pc = 0x802B8C44;
                }
            }
            0x802B8C44 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x18CE)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8C98; return;
                } else {
                    cur_pc = 0x802B8C5C;
                }
            }
            0x802B8C5C => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x18CA)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8C98; return;
                } else {
                    cur_pc = 0x802B8C74;
                }
            }
            0x802B8C74 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF31C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFEu64;
                n.r[31] = 0xFFFFFFFF802B8C8Cu64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A9B1C; return;
            }
            0x802B8C8C => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF31C)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802B8C98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8c98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8C98 => {
                cyc += 18;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as i16 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[4] = 0xFEu64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF802B8CE0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802582C4; return;
            }
            0x802B8CE0 => {
                cyc += 9;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF326)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B8D04 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF240)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92AC; return;
                } else {
                    cur_pc = 0x802B8D28;
                }
            }
            0x802B8D28 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92F8; return;
                } else {
                    cur_pc = 0x802B8D30;
                }
            }
            0x802B8D30 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9110; return;
                } else {
                    cur_pc = 0x802B8D38;
                }
            }
            0x802B8D38 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B90C8; return;
                } else {
                    cur_pc = 0x802B8D40;
                }
            }
            0x802B8D40 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8E70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8D48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8d48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8D48 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    cur_pc = 0x802B8DBC;
                } else {
                    cur_pc = 0x802B8D50;
                }
            }
            0x802B8D50 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B8D5C;
                } else {
                    cur_pc = 0x802B8D58;
                }
            }
            0x802B8D58 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802B8D58); return;
            }
            0x802B8D5C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8D6Cu64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B8D6C => {
                cyc += 5;
                n.fpu_mtc1(2, 0u32);
                n.fpu_s(50, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B8DA8;
                } else {
                    cur_pc = 0x802B8D80;
                }
            }
            0x802B8D80 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B8D94u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B8D94 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B8DA8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B8DA8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92AC; return;
                } else {
                    cur_pc = 0x802B8DBC;
                }
            }
            0x802B8DBC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8DCCu64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B8DCC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B8DE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8DD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8dd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8DD8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF32E)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                cur_pc = 0x802B8DE8;
            }
            0x802B8DE8 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF304)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[13];
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B8E44;
                } else {
                    cur_pc = 0x802B8E08;
                }
            }
            0x802B8E08 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B8E28;
                } else {
                    cur_pc = 0x802B8E10;
                }
            }
            0x802B8E10 => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B8E3C;
                } else {
                    cur_pc = 0x802B8E20;
                }
            }
            0x802B8E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r[11];
                if b_taken {
                    cur_pc = 0x802B8E3C;
                } else {
                    cur_pc = 0x802B8E28;
                }
            }
            0x802B8E28 => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B8E3C;
                } else {
                    cur_pc = 0x802B8E38;
                }
            }
            0x802B8E38 => {
                cyc += 2;
                n.r[13] = n.r[11];
                cur_pc = 0x802B8E3C;
            }
            0x802B8E3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B8E44;
                }
            }
            0x802B8E44 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF32E)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B8E58;
                }
            }
            0x802B8E58 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.w8(n.r[13] as u32, n.r[12] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[11] as u32, 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8E70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8E70 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8030)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFA0)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[13];
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B8ED0;
                } else {
                    cur_pc = 0x802B8E94;
                }
            }
            0x802B8E94 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B8EB4;
                } else {
                    cur_pc = 0x802B8E9C;
                }
            }
            0x802B8E9C => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B8EC8;
                } else {
                    cur_pc = 0x802B8EAC;
                }
            }
            0x802B8EAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r[11];
                if b_taken {
                    cur_pc = 0x802B8EC8;
                } else {
                    cur_pc = 0x802B8EB4;
                }
            }
            0x802B8EB4 => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B8EC8;
                } else {
                    cur_pc = 0x802B8EC4;
                }
            }
            0x802B8EC4 => {
                cyc += 2;
                n.r[13] = n.r[11];
                cur_pc = 0x802B8EC8;
            }
            0x802B8EC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B8ED0;
                }
            }
            0x802B8ED0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8EE0u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B8EE0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B8EEC;
                }
            }
            0x802B8EEC => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF32D)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r64((n.r[11] as u32).wrapping_add(0x4A90));
                n.r[1] = 0x1000u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B909C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B8F10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8f10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8F10 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802B8F90;
            }
            0x802B8F90 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0xD14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B8FB8u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0xD0C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b8fb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B8FB8 => {
                cyc += 6;
                n.r[2] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[3] = 0x88B8u64;
                n.r[2] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (4001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9018; return;
                } else {
                    cur_pc = 0x802B8FD0;
                }
            }
            0x802B8FD0 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B8FE0;
                } else {
                    cur_pc = 0x802B8FDC;
                }
            }
            0x802B8FDC => {
                cyc += 2;
                n.r[2] = 0x7FFFu64;
                cur_pc = 0x802B8FE0;
            }
            0x802B8FE0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x28u64;
                n.r[31] = 0xFFFFFFFF802B9000u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B9000 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r[2];
                n.r[5] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B9018u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9018(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9018 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
                cur_pc = 0x802B9098;
            }
            0x802B9098 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B909C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b909c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B909C => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[12] = 0x5u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B90C0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B90C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B90C8;
                }
            }
            0x802B90C8 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (21i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B90E4;
                } else {
                    cur_pc = 0x802B90D8;
                }
            }
            0x802B90D8 => {
                cyc += 3;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B978C; return;
                } else {
                    cur_pc = 0x802B90E4;
                }
            }
            0x802B90E4 => {
                cyc += 8;
                n.r[11] = 0x14u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[11] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[13] = 0x3u64;
                n.w8(n.r[12] as u32, n.r[13] as u8);
                n.r[31] = 0xFFFFFFFF802B9104u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x802B988C; return;
            }
            0x802B9104 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF320)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[17] as u32);
                cur_pc = 0x802B9110;
            }
            0x802B9110 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802B9138;
                } else {
                    cur_pc = 0x802B9124;
                }
            }
            0x802B9124 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9148; return;
                } else {
                    cur_pc = 0x802B9130;
                }
            }
            0x802B9130 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9148; return;
                } else {
                    cur_pc = 0x802B9138;
                }
            }
            0x802B9138 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9148; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B9144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9144 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                cur_pc = 0x802B9148;
            }
            0x802B9148 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B9150u64;
                n.w16(n.r[11] as u32, n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x802B988C; return;
            }
            0x802B9150 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9248; return;
                } else {
                    cur_pc = 0x802B9158;
                }
            }
            0x802B9158 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF308)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r[17];
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[15] = (n.r[12] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B9188;
                } else {
                    cur_pc = 0x802B9184;
                }
            }
            0x802B9184 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B9188;
            }
            0x802B9188 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 10) as i32 as i64 as u64;
                n.divu(n.r[15] as u32, n.r[13] as u32);
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802B91A4;
                } else {
                    cur_pc = 0x802B91A0;
                }
            }
            0x802B91A0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B91A0); return;
            }
            0x802B91A4 => {
                cyc += 5;
                n.multu(n.r[15] as u32, n.r[10] as u32);
                n.r[15] = n.lo;
                n.r[15] = ((n.r[15] as u32) >> 10) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B91BC; return;
                } else {
                    cur_pc = 0x802B91B8;
                }
            }
            0x802B91B8 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B91BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b91bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B91BC => {
                cyc += 12;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF30C)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r[17];
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[15] = (n.r[12] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B91F0;
                } else {
                    cur_pc = 0x802B91EC;
                }
            }
            0x802B91EC => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B91F0;
            }
            0x802B91F0 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 10) as i32 as i64 as u64;
                n.divu(n.r[15] as u32, n.r[13] as u32);
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802B920C;
                } else {
                    cur_pc = 0x802B9208;
                }
            }
            0x802B9208 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B9208); return;
            }
            0x802B920C => {
                cyc += 5;
                n.multu(n.r[15] as u32, n.r[10] as u32);
                n.r[15] = n.lo;
                n.r[15] = ((n.r[15] as u32) >> 10) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B9224;
                } else {
                    cur_pc = 0x802B9220;
                }
            }
            0x802B9220 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B9224;
            }
            0x802B9224 => {
                cyc += 3;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9230u64;
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802B988C; return;
            }
            0x802B9230 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF320)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B9248; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9248(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9248 => {
                cyc += 21;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF308)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF30C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[12] = 0x4u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B929Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B929C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B92A4;
                }
            }
            0x802B92A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[17] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97F4; return;
                } else {
                    cur_pc = 0x802B92AC;
                }
            }
            0x802B92AC => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B92DC;
                } else {
                    cur_pc = 0x802B92C4;
                }
            }
            0x802B92C4 => {
                cyc += 4;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92F0; return;
                } else {
                    cur_pc = 0x802B92D4;
                }
            }
            0x802B92D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92F0; return;
                } else {
                    cur_pc = 0x802B92DC;
                }
            }
            0x802B92DC => {
                cyc += 4;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B92F0; return;
                } else {
                    cur_pc = 0x802B92EC;
                }
            }
            0x802B92EC => {
                cyc += 2;
                n.r[12] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802B92F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b92f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B92F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[11] as u32, n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B978C; return;
                } else {
                    cur_pc = 0x802B92F8;
                }
            }
            0x802B92F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B9300u64;
                n.cycles = cyc; n.pc = 0x802B988C; return;
            }
            0x802B9300 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r64((n.r[12] as u32).wrapping_add(0x4A90));
                n.r[1] = 0x800u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B95AC; return;
                } else {
                    cur_pc = 0x802B9314;
                }
            }
            0x802B9314 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x1Au64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802B9350;
                } else {
                    cur_pc = 0x802B9328;
                }
            }
            0x802B9328 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x1Du64;
                if b_taken {
                    cur_pc = 0x802B9350;
                } else {
                    cur_pc = 0x802B9330;
                }
            }
            0x802B9330 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x3Au64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9358; return;
                } else {
                    cur_pc = 0x802B9338;
                }
            }
            0x802B9338 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9358; return;
                } else {
                    cur_pc = 0x802B9340;
                }
            }
            0x802B9340 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9358; return;
                } else {
                    cur_pc = 0x802B9348;
                }
            }
            0x802B9348 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x7530u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9360; return;
                } else {
                    cur_pc = 0x802B9350;
                }
            }
            0x802B9350 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0xBB80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9360; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B9358; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9358(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9358 => {
                cyc += 3;
                n.r[12] = 0x10000u64;
                n.r[12] = n.r[12] | 0x1170u64;
                cur_pc = 0x802B9360;
            }
            0x802B9360 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B95AC; return;
                } else {
                    cur_pc = 0x802B936C;
                }
            }
            0x802B936C => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[1] as u32).wrapping_add(0x4A98), n.r[11]);
                cur_pc = 0x802B9378;
            }
            0x802B9378 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5D40)) as i32 as i64 as u64;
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
                n.cycles = cyc; n.pc = 0x802B93EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b93ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B93EC => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                cur_pc = 0x802B93F8;
            }
            0x802B93F8 => {
                cyc += 3;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[31] = 0xFFFFFFFF802B9404u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802B9404 => {
                cyc += 33;
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[11] = 0xFFFFFFFF80370000u64;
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
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FBC)) as i32 as i64 as u64;
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.cycles = cyc; n.pc = 0x802B9484; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9484(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9484 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF8), n.r[11] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FB8)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802B949C;
            }
            0x802B949C => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[4] = 0x4000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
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
                cur_pc = 0x802B9504;
            }
            0x802B9504 => {
                cyc += 7;
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.cycles = cyc; n.pc = 0x802B951C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b951c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B951C => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.w32((n.r[1] as u32).wrapping_sub(0xCF4), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF802B952Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802B952C => {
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
                cur_pc = 0x802B95AC;
            }
            0x802B95AC => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (2000i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9778; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B95B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b95b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B95B8 => {
                cyc += 5;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (161i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B95D0;
                } else {
                    cur_pc = 0x802B95CC;
                }
            }
            0x802B95CC => {
                cyc += 2;
                n.r[8] = 0xA0u64;
                cur_pc = 0x802B95D0;
            }
            0x802B95D0 => {
                cyc += 10;
                n.r[15] = n.r[11];
                n.r[9] = n.r[16];
                n.r[11] = n.r[14];
                n.r[16] = n.r[13];
                n.r[14] = n.r[17];
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[8] as u16);
                n.r[12] = n.r[9];
                n.r[13] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B95F8u64;
                n.r[6] = n.r[14];
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802B95F8 => {
                cyc += 3;
                n.r[1] = if (n.r[22] as i64) < (1025i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B9630;
                } else {
                    cur_pc = 0x802B9604;
                }
            }
            0x802B9604 => {
                cyc += 3;
                n.r[13] = n.r[14];
                n.r[31] = 0xFFFFFFFF802B9610u64;
                n.r[14] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802B9610 => {
                cyc += 4;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = if (n.r[22] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B9630;
                } else {
                    cur_pc = 0x802B9620;
                }
            }
            0x802B9620 => {
                cyc += 3;
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B962Cu64;
                n.r[13] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802B962C => {
                cyc += 2;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                cur_pc = 0x802B9630;
            }
            0x802B9630 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9640u64;
                n.r[7] = n.r[22];
                n.cycles = cyc; n.pc = 0x802ACE38; return;
            }
            0x802B9640 => {
                cyc += 5;
                n.r[17] = ((n.r[7] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFu64;
                n.r[18] = ((n.r[9] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9654u64;
                n.r[7] = ((n.r[8] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACE38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9654(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9654 => {
                cyc += 8;
                n.r[19] = ((n.r[7] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[9] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B9678;
                } else {
                    cur_pc = 0x802B9674;
                }
            }
            0x802B9674 => {
                cyc += 2;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B9678;
            }
            0x802B9678 => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B9684;
                } else {
                    cur_pc = 0x802B9680;
                }
            }
            0x802B9680 => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B9684;
            }
            0x802B9684 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[19] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B9694;
                } else {
                    cur_pc = 0x802B9690;
                }
            }
            0x802B9690 => {
                cyc += 2;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B9694;
            }
            0x802B9694 => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B96A0;
                } else {
                    cur_pc = 0x802B969C;
                }
            }
            0x802B969C => {
                cyc += 2;
                n.r[20] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B96A0;
            }
            0x802B96A0 => {
                cyc += 4;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B96B8; return;
                } else {
                    cur_pc = 0x802B96B0;
                }
            }
            0x802B96B0 => {
                cyc += 3;
                n.r[8] = 0xFFFu64;
                n.r[22] = ((n.r[8] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B96B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b96b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B96B8 => {
                cyc += 5;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[8];
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[1] = if (n.r[11] as i64) < (-2047i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B96E8;
                } else {
                    cur_pc = 0x802B96CC;
                }
            }
            0x802B96CC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B96E0;
                } else {
                    cur_pc = 0x802B96D4;
                }
            }
            0x802B96D4 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B96FC;
                } else {
                    cur_pc = 0x802B96E0;
                }
            }
            0x802B96E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B96FC;
                } else {
                    cur_pc = 0x802B96E8;
                }
            }
            0x802B96E8 => {
                cyc += 3;
                n.r[1] = if (n.r[11] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B96FC;
                } else {
                    cur_pc = 0x802B96F4;
                }
            }
            0x802B96F4 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B96FC;
            }
            0x802B96FC => {
                cyc += 3;
                n.r[11] = ((n.r[11] as u32) >> 6) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) > 0;
                n.r[12] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B971C;
                } else {
                    cur_pc = 0x802B9708;
                }
            }
            0x802B9708 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (-2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9750; return;
                } else {
                    cur_pc = 0x802B9714;
                }
            }
            0x802B9714 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9728; return;
                } else {
                    cur_pc = 0x802B971C;
                }
            }
            0x802B971C => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9750; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B9728; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9728(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9728 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B9748;
                } else {
                    cur_pc = 0x802B9744;
                }
            }
            0x802B9744 => {
                cyc += 2;
                n.r[10] = n.r[12];
                cur_pc = 0x802B9748;
            }
            0x802B9748 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[9] as u32, n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x802B978C;
                } else {
                    cur_pc = 0x802B9750;
                }
            }
            0x802B9750 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B9770;
                } else {
                    cur_pc = 0x802B976C;
                }
            }
            0x802B976C => {
                cyc += 2;
                n.r[10] = n.r[11];
                cur_pc = 0x802B9770;
            }
            0x802B9770 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[9] as u32, n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x802B978C;
                } else {
                    cur_pc = 0x802B9778;
                }
            }
            0x802B9778 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[9] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802B978C;
                } else {
                    cur_pc = 0x802B978C;
                }
            }
            0x802B978C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[9] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97C0; return;
                } else {
                    cur_pc = 0x802B97AC;
                }
            }
            0x802B97AC => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97C8; return;
                } else {
                    cur_pc = 0x802B97B4;
                }
            }
            0x802B97B4 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B97C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B97C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b97c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B97C0 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B97C8;
            }
            0x802B97C8 => {
                cyc += 9;
                n.fpu_mtc1(12, 0u32);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[12] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[12] as u16);
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B97ECu64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802B97EC => {
                cyc += 3;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.w32(n.r[17] as u32, n.r[9] as u32);
                cur_pc = 0x802B97F4;
            }
            0x802B97F4 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF32C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B987C; return;
                } else {
                    cur_pc = 0x802B980C;
                }
            }
            0x802B980C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B987C; return;
                } else {
                    cur_pc = 0x802B9814;
                }
            }
            0x802B9814 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8074)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9824u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A5604; return;
            }
            0x802B9824 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF304)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[9];
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B987C; return;
                } else {
                    cur_pc = 0x802B9844;
                }
            }
            0x802B9844 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9864; return;
                } else {
                    cur_pc = 0x802B984C;
                }
            }
            0x802B984C => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9878; return;
                } else {
                    cur_pc = 0x802B985C;
                }
            }
            0x802B985C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9878; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B9864; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9864(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9864 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B9878;
                } else {
                    cur_pc = 0x802B9874;
                }
            }
            0x802B9874 => {
                cyc += 2;
                n.r[9] = n.r[11];
                cur_pc = 0x802B9878;
            }
            0x802B9878 => {
                cyc += 2;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                cur_pc = 0x802B987C;
            }
            0x802B987C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B988C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF308)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF30C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B98D0u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802B98D0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B98E0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.cycles = cyc; n.pc = 0x802B98EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b98ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B98EC => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.r[9] = 0xA0u64;
                n.r[10] = 0xA0u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[8] as u32);
                n.fpu_mtc1(2, n.r[10] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.fpu_w(32, 0, 0);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0xD1A)) as i16 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_w(32, 2, 2);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.fpu_s(3, 20, 0, 2);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                cur_pc = 0x802B9960;
            }
            0x802B9960 => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.cycles = cyc; n.pc = 0x802B996C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b996c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B996C => {
                cyc += 14;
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
                let b_taken = n.r[4] == n.r[8];
                n.w16((n.r[1] as u32).wrapping_sub(0xD1A), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B99E4; return;
                } else {
                    cur_pc = 0x802B99A4;
                }
            }
            0x802B99A4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xD18)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B99E4; return;
                } else {
                    cur_pc = 0x802B99B4;
                }
            }
            0x802B99B4 => {
                cyc += 12;
                n.fpu_mtc1(0, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x26F0));
                n.fpu_w(32, 0, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26EC));
                n.r[5] = 0x10u64;
                n.fpu_s(2, 6, 0, 2);
                n.fpu_s(0, 4, 4, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802B99E4u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b99e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B99E4 => {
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
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                cur_pc = 0x802B9A64;
            }
            0x802B9A64 => {
                cyc += 6;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.r[3] = 0x0u64;
                n.r[2] = 0x2u64;
                n.fpu_s(6, 0, 20, 0);
                n.r[31] = 0xFFFFFFFF802B9A7Cu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9a7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9A7C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF324)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802B9A9C;
                } else {
                    cur_pc = 0x802B9A94;
                }
            }
            0x802B9A94 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802B9AA0;
                } else {
                    cur_pc = 0x802B9A9C;
                }
            }
            0x802B9A9C => {
                cyc += 2;
                n.r[8] = 0x0u64;
                cur_pc = 0x802B9AA0;
            }
            0x802B9AA0 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802B9AEC;
                } else {
                    cur_pc = 0x802B9AA8;
                }
            }
            0x802B9AA8 => {
                cyc += 15;
                n.r[9] = 0x20u64;
                n.r[10] = 0x20u64;
                n.r[8] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[8] as u32);
                n.fpu_mtc1(2, n.r[10] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.fpu_w(32, 0, 0);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 0, 0, 2);
                n.r[31] = 0xFFFFFFFF802B9AE4u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B9AE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9B3C; return;
                } else {
                    cur_pc = 0x802B9AEC;
                }
            }
            0x802B9AEC => {
                cyc += 3;
                n.r[9] = 0x20u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9AFC; return;
                } else {
                    cur_pc = 0x802B9AF8;
                }
            }
            0x802B9AF8 => {
                cyc += 2;
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B9AFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9afc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9AFC => {
                cyc += 16;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[8] as u32);
                n.fpu_mtc1(2, n.r[9] as u32);
                n.r[1] = 0x3F000000u64;
                n.fpu_w(32, 0, 0);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF40)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(0, 0, 0, 2);
                n.r[31] = 0xFFFFFFFF802B9B3Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B9B3C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B9B4C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF2F8)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B9B90;
                } else {
                    cur_pc = 0x802B9B7C;
                }
            }
            0x802B9B7C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B9BA0; return;
                } else {
                    cur_pc = 0x802B9B90;
                }
            }
            0x802B9B90 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B9BA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9ba0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9BA0 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B9BE4u64;
                n.r[23] = 0x5208u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B9BE4 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B9C08;
                } else {
                    cur_pc = 0x802B9BF8;
                }
            }
            0x802B9BF8 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF2FC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B9C14;
                } else {
                    cur_pc = 0x802B9C08;
                }
            }
            0x802B9C08 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF300)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B9C14;
            }
            0x802B9C14 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF2F8)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFEu64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9C38u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B9C38 => {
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

pub fn f_802b9c50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9C50 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[8] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFu64;
                n.r[31] = 0xFFFFFFFF802B9CD0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9cd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9CD0 => {
                cyc += 23;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6F4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6F8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6FC)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[17] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x92A), 0u64 as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF6F0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF802B9D2Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF630)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            0x802B9D2C => {
                cyc += 10;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[14] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[14] as u16);
                n.r[9] = 0x5u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x902), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x900), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B9D54u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x8FF), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BA074; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9d54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9D54 => {
                cyc += 33;
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x4B0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE70u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x4B0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFB50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x1A4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x4D8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE5Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x4D8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x1A4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFB28u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0x7FFFu64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B9DD4;
            }
            0x802B9DD4 => {
                cyc += 6;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9DECu64;
                n.r[24] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9dec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9DEC => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B9E28u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B9E28 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9E3Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B9E3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9E50u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B9E50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9E64u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B9E64 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9E7Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B9E7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9E90u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9e90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9E90 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B9EA4u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B9EA4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9EB4u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B9EB4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B9EC8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B9EC8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B9EDCu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B9EDC => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9F04u64;
                n.r[11] = 0x59D8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B9F04 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xFFu64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x3Cu64;
                n.r[31] = 0xFFFFFFFF802B9F1Cu64;
                n.r[7] = 0x3Cu64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B9F1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B9F24u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BABEC; return;
            }
            0x802B9F24 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF630)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B9F38u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802BA354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9f38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9F38 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B9F70u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B9F70 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B9F84u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B9F84 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B9F98u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B9F98 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B9FACu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B9FAC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B9FC0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B9FC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B9FD4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B9FD4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B9FE8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b9fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B9FE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B9FFCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B9FFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BA010u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

