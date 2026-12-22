// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802B6FD8 {
            if v_pc < 0x802B67CC {
                if v_pc < 0x802B6490 {
                    if v_pc < 0x802B61E4 {
                        if v_pc >= 0x802B602C && v_pc <= 0x802B606C { f_802b602c(n); }
                        else                         if v_pc >= 0x802B60BC && v_pc <= 0x802B615C { f_802b60bc(n); }
                        else                         if v_pc >= 0x802B6168 && v_pc <= 0x802B61DC { f_802b6168(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B61E4 && v_pc <= 0x802B6278 { f_802b61e4(n); }
                        else                         if v_pc >= 0x802B6294 && v_pc <= 0x802B6338 { f_802b6294(n); }
                        else                         if v_pc >= 0x802B6340 && v_pc <= 0x802B63C8 { f_802b6340(n); }
                        else                         if v_pc >= 0x802B63E0 && v_pc <= 0x802B6488 { f_802b63e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B6604 {
                        if v_pc >= 0x802B6490 && v_pc <= 0x802B64E4 { f_802b6490(n); }
                        else                         if v_pc >= 0x802B64F4 && v_pc <= 0x802B6560 { f_802b64f4(n); }
                        else                         if v_pc >= 0x802B6568 && v_pc <= 0x802B65DC { f_802b6568(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B6604 && v_pc <= 0x802B6674 { f_802b6604(n); }
                        else                         if v_pc >= 0x802B6680 && v_pc <= 0x802B66E8 { f_802b6680(n); }
                        else                         if v_pc >= 0x802B6710 && v_pc <= 0x802B6770 { f_802b6710(n); }
                        else                         if v_pc >= 0x802B6784 && v_pc <= 0x802B67C4 { f_802b6784(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B6BA4 {
                    if v_pc < 0x802B69A4 {
                        if v_pc >= 0x802B67CC && v_pc <= 0x802B6848 { f_802b67cc(n); }
                        else                         if v_pc >= 0x802B6880 && v_pc <= 0x802B6910 { f_802b6880(n); }
                        else                         if v_pc >= 0x802B6924 && v_pc <= 0x802B6924 { f_802b6924(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B69A4 && v_pc <= 0x802B69A4 { f_802b69a4(n); }
                        else                         if v_pc >= 0x802B69F8 && v_pc <= 0x802B6A88 { f_802b69f8(n); }
                        else                         if v_pc >= 0x802B6A98 && v_pc <= 0x802B6AD0 { f_802b6a98(n); }
                        else                         if v_pc >= 0x802B6B10 && v_pc <= 0x802B6BA0 { f_802b6b10(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B6D84 {
                        if v_pc >= 0x802B6BA4 && v_pc <= 0x802B6C28 { f_802b6ba4(n); }
                        else                         if v_pc >= 0x802B6C48 && v_pc <= 0x802B6CC4 { f_802b6c48(n); }
                        else                         if v_pc >= 0x802B6CD4 && v_pc <= 0x802B6D64 { f_802b6cd4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B6D84 && v_pc <= 0x802B6E20 { f_802b6d84(n); }
                        else                         if v_pc >= 0x802B6E28 && v_pc <= 0x802B6EB0 { f_802b6e28(n); }
                        else                         if v_pc >= 0x802B6ED4 && v_pc <= 0x802B6F40 { f_802b6ed4(n); }
                        else                         if v_pc >= 0x802B6F54 && v_pc <= 0x802B6FD0 { f_802b6f54(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802B77D0 {
                if v_pc < 0x802B73CC {
                    if v_pc < 0x802B719C {
                        if v_pc >= 0x802B6FD8 && v_pc <= 0x802B7060 { f_802b6fd8(n); }
                        else                         if v_pc >= 0x802B7074 && v_pc <= 0x802B70E4 { f_802b7074(n); }
                        else                         if v_pc >= 0x802B70F0 && v_pc <= 0x802B718C { f_802b70f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B719C && v_pc <= 0x802B722C { f_802b719c(n); }
                        else                         if v_pc >= 0x802B7230 && v_pc <= 0x802B72C0 { f_802b7230(n); }
                        else                         if v_pc >= 0x802B72DC && v_pc <= 0x802B7324 { f_802b72dc(n); }
                        else                         if v_pc >= 0x802B7340 && v_pc <= 0x802B73C0 { f_802b7340(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B756C {
                        if v_pc >= 0x802B73CC && v_pc <= 0x802B73CC { f_802b73cc(n); }
                        else                         if v_pc >= 0x802B744C && v_pc <= 0x802B74E0 { f_802b744c(n); }
                        else                         if v_pc >= 0x802B74F4 && v_pc <= 0x802B7558 { f_802b74f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B756C && v_pc <= 0x802B756C { f_802b756c(n); }
                        else                         if v_pc >= 0x802B75EC && v_pc <= 0x802B7650 { f_802b75ec(n); }
                        else                         if v_pc >= 0x802B7688 && v_pc <= 0x802B771C { f_802b7688(n); }
                        else                         if v_pc >= 0x802B772C && v_pc <= 0x802B77A0 { f_802b772c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B7C00 {
                    if v_pc < 0x802B7988 {
                        if v_pc >= 0x802B77D0 && v_pc <= 0x802B7834 { f_802b77d0(n); }
                        else                         if v_pc >= 0x802B7860 && v_pc <= 0x802B78E4 { f_802b7860(n); }
                        else                         if v_pc >= 0x802B78F4 && v_pc <= 0x802B7980 { f_802b78f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B7988 && v_pc <= 0x802B79D8 { f_802b7988(n); }
                        else                         if v_pc >= 0x802B7A38 && v_pc <= 0x802B7AB8 { f_802b7a38(n); }
                        else                         if v_pc >= 0x802B7ADC && v_pc <= 0x802B7B68 { f_802b7adc(n); }
                        else                         if v_pc >= 0x802B7B78 && v_pc <= 0x802B7BE8 { f_802b7b78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B7E48 {
                        if v_pc >= 0x802B7C00 && v_pc <= 0x802B7C90 { f_802b7c00(n); }
                        else                         if v_pc >= 0x802B7C98 && v_pc <= 0x802B7D3C { f_802b7c98(n); }
                        else                         if v_pc >= 0x802B7D44 && v_pc <= 0x802B7D9C { f_802b7d44(n); }
                        else                         if v_pc >= 0x802B7DA0 && v_pc <= 0x802B7E3C { f_802b7da0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B7E48 && v_pc <= 0x802B7EC0 { f_802b7e48(n); }
                        else                         if v_pc >= 0x802B7EC8 && v_pc <= 0x802B7EC8 { f_802b7ec8(n); }
                        else                         if v_pc >= 0x802B7F44 && v_pc <= 0x802B7FD8 { f_802b7f44(n); }
                        else                         if v_pc >= 0x802B7FEC && v_pc <= 0x802B7FFC { f_802b7fec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802B602C || nxt > 0x802B7FFC { return; }
    }
}

pub fn f_802b602c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B602C => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6038u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B6038 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6040u64;
                n.cycles = cyc; n.pc = 0x802B7030; return;
            }
            0x802B6040 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B606Cu64;
                n.r[5] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B606C => {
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

pub fn f_802b60bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B60BC => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[7] = 0x5u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B60F0u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802B60F0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B6100 => {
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B613Cu64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B613C => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B615Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802B615C => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6168u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6168 => {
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
            0x802B618C => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                cur_pc = 0x802B6194;
            }
            0x802B6194 => {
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
                n.r[31] = 0xFFFFFFFF802B61C8u64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802B61C8 => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B61DCu64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802B61DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B61E4u64;
                n.cycles = cyc; n.pc = 0x802B7240; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b61e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B61E4 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[25] = 0x2D0u64;
                n.r[30] = 0x2D0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6244u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B6244 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B624Cu64;
                n.cycles = cyc; n.pc = 0x802B7030; return;
            }
            0x802B624C => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6278u64;
                n.r[5] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B6278 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6294(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6294 => {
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
                cur_pc = 0x802B62C4;
            }
            0x802B62C4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802B62E8u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B60BC; return;
            }
            0x802B62E8 => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6314u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802B6314 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6328;
                } else {
                    cur_pc = 0x802B6320;
                }
            }
            0x802B6320 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6328u64;
                n.cycles = cyc; n.pc = 0x802B6C28; return;
            }
            0x802B6328 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6340; return;
                } else {
                    cur_pc = 0x802B6338;
                }
            }
            0x802B6338 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6340u64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6340(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6340 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6348u64;
                n.cycles = cyc; n.pc = 0x802B7240; return;
            }
            0x802B6348 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6350u64;
                n.cycles = cyc; n.pc = 0x802B7168; return;
            }
            0x802B6350 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B636Cu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7834; return;
            }
            0x802B636C => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEB58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[13] as u32) as u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B638Cu64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B638C => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6398u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B6398 => {
                cyc += 5;
                n.r[1] = 0x44340000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B63ACu64;
                n.r[15] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B63AC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x14A0)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B63C8;
                } else {
                    cur_pc = 0x802B63BC;
                }
            }
            0x802B63BC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B63C8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEB5A)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B63C8 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B63E0u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b63e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B63E0 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[25] = 0x2D0u64;
                n.r[30] = 0x2D0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6418u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B6418 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B645C;
                } else {
                    cur_pc = 0x802B6440;
                }
            }
            0x802B6440 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B6454u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B6454 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B6470;
                } else {
                    cur_pc = 0x802B645C;
                }
            }
            0x802B645C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B6470u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B6470 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B64B0; return;
                } else {
                    cur_pc = 0x802B6480;
                }
            }
            0x802B6480 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6488u64;
                n.cycles = cyc; n.pc = 0x802794F0; return;
            }
            0x802B6488 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                n.r[1] = 0x3E800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B64BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6490; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6490(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6490 => {
                cyc += 2;
                n.fpu_mtc1(12, n.r[1] as u32);
                cur_pc = 0x802B6494;
            }
            0x802B6494 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[4] = 0x6u64;
                n.r[5] = n.fpu_mfc1(12);
                n.r[31] = 0xFFFFFFFF802B64A8u64;
                n.r[6] = 0x64u64;
                n.cycles = cyc; n.pc = 0x80278EB0; return;
            }
            0x802B64A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B64BC;
                } else {
                    cur_pc = 0x802B64B0;
                }
            }
            0x802B64B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B64B8u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802B64B4 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                cur_pc = 0x802B64B8;
            }
            0x802B64B8 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                cur_pc = 0x802B64BC;
            }
            0x802B64BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B64C4u64;
                n.cycles = cyc; n.pc = 0x802B69F8; return;
            }
            0x802B64C4 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEB5E)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802B64E4;
                } else {
                    cur_pc = 0x802B64D8;
                }
            }
            0x802B64D8 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6544; return;
                } else {
                    cur_pc = 0x802B64E4;
                }
            }
            0x802B64E4 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6544; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B64F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b64f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B64F4 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEB5E)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6508u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            0x802B6508 => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B6544;
                } else {
                    cur_pc = 0x802B6518;
                }
            }
            0x802B6518 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x30000u64;
                n.r[9] = n.r[9] | 0xD40u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x5u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6544u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B6544 => {
                cyc += 7;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6560u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC284; return;
            }
            0x802B6560 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6568u64;
                n.cycles = cyc; n.pc = 0x802B7030; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6568(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6568 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D20)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x8u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x64u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B65B4u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B65B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B65BCu64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802B65BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B65C4u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802B65C4 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                n.r[9] = 0xCu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = n.r[5] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x149F), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6638; return;
                } else {
                    cur_pc = 0x802B65DC;
                }
            }
            0x802B65DC => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x149F), n.r[9] as u8);
                n.r[1] = 0x40u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B67C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6604; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6604(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6604 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B6620u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B6620 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6698; return;
                } else {
                    cur_pc = 0x802B6630;
                }
            }
            0x802B6630 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B67C4; return;
                } else {
                    cur_pc = 0x802B6638;
                }
            }
            0x802B6638 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6640u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802B6640 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B6650u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x14A0), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B6650 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B6664;
                } else {
                    cur_pc = 0x802B6660;
                }
            }
            0x802B6660 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B6664;
            }
            0x802B6664 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B6674;
                } else {
                    cur_pc = 0x802B6670;
                }
            }
            0x802B6670 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B6674;
            }
            0x802B6674 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6688; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6680; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6680(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6680 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B6688;
            }
            0x802B6688 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6754; return;
                } else {
                    cur_pc = 0x802B6690;
                }
            }
            0x802B6690 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6754; return;
                } else {
                    cur_pc = 0x802B669C;
                }
            }
            0x802B6698 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802B669C;
            }
            0x802B669C => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x14A0), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B66D0;
                } else {
                    cur_pc = 0x802B66B4;
                }
            }
            0x802B66B4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B66E8;
                } else {
                    cur_pc = 0x802B66D0;
                }
            }
            0x802B66D0 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B66E8;
            }
            0x802B66E8 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6710u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6710(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6710 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (80i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B672C;
                } else {
                    cur_pc = 0x802B671C;
                }
            }
            0x802B671C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B673C;
                } else {
                    cur_pc = 0x802B6724;
                }
            }
            0x802B6724 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x50u64;
                if b_taken {
                    cur_pc = 0x802B673C;
                } else {
                    cur_pc = 0x802B672C;
                }
            }
            0x802B672C => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-79i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B673C;
                } else {
                    cur_pc = 0x802B6738;
                }
            }
            0x802B6738 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFB0u64;
                cur_pc = 0x802B673C;
            }
            0x802B673C => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B674Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802B7030; return;
            }
            0x802B674C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B67CC; return;
                } else {
                    cur_pc = 0x802B6754;
                }
            }
            0x802B6754 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B675Cu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B675C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802B6770u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2720));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B6770 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x14A6), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B6784u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6784 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B678Cu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802B678C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B67CC; return;
                } else {
                    cur_pc = 0x802B67A0;
                }
            }
            0x802B67A0 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B67BCu64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B67BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B67CC; return;
                } else {
                    cur_pc = 0x802B67C4;
                }
            }
            0x802B67C4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x14A0), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B67CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b67cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B67CC => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802B6848u64;
                n.r[5] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B6848 => {
                cyc += 14;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x14C8)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x14C4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x14C0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D20)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x77D0), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802B6880u64;
                n.r[24] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802AC2A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6880(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6880 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x149F)) as i8 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B69A4; return;
                } else {
                    cur_pc = 0x802B6890;
                }
            }
            0x802B6890 => {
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
                cur_pc = 0x802B6910;
            }
            0x802B6910 => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF802B6924u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6924(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6924 => {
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
                n.cycles = cyc; n.pc = 0x802B69A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b69a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B69A4 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b69f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B69F8 => {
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
                cur_pc = 0x802B6A78;
            }
            0x802B6A78 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6BA4; return;
                } else {
                    cur_pc = 0x802B6A88;
                }
            }
            0x802B6A88 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6BA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6A98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6a98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6A98 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6BA4; return;
                } else {
                    cur_pc = 0x802B6AA8;
                }
            }
            0x802B6AA8 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6BA4; return;
                } else {
                    cur_pc = 0x802B6AB4;
                }
            }
            0x802B6AB4 => {
                cyc += 7;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x14AC));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6B10; return;
                } else {
                    cur_pc = 0x802B6AD0;
                }
            }
            0x802B6AD0 => {
                cyc += 16;
                n.fpu_s(1, 0, 2, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x41A00000u64;
                n.r[11] = 0x28u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[9] = n.fpu_mfc1(0);
                n.r[10] = n.r[9];
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6B4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6B10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6b10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6B10 => {
                cyc += 16;
                n.fpu_s(1, 0, 0, 2);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x41A00000u64;
                n.r[11] = 0x28u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[9] = n.fpu_mfc1(0);
                n.r[10] = n.r[9];
                n.r[10] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x802B6B4C;
            }
            0x802B6B4C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x14C8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802B6B58;
            }
            0x802B6B58 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x14C0)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFE70u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0x190u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x5u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                cur_pc = 0x802B6B90;
            }
            0x802B6B90 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802B6BA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802B6BA0 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B6BA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6ba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6BA4 => {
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
                cur_pc = 0x802B6C20;
            }
            0x802B6C20 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B6C28 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0x45800000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x43B40000u64;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x802B6C48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6c48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6C48 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[22] = n.fpu_mfc1(0);
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6C78;
                } else {
                    cur_pc = 0x802B6C74;
                }
            }
            0x802B6C74 => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802B6C78;
            }
            0x802B6C78 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = n.r16((n.r[22] as u32).wrapping_sub(0x14A4)) as i16 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B6C90;
                } else {
                    cur_pc = 0x802B6C8C;
                }
            }
            0x802B6C8C => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B6C90;
            }
            0x802B6C90 => {
                cyc += 3;
                n.r[1] = if (n.r[21] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6CA0;
                } else {
                    cur_pc = 0x802B6C9C;
                }
            }
            0x802B6C9C => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                cur_pc = 0x802B6CA0;
            }
            0x802B6CA0 => {
                cyc += 8;
                n.r[3] = 0x55u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.fpu_mtc1(2, 0u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6CC4;
                } else {
                    cur_pc = 0x802B6CC0;
                }
            }
            0x802B6CC0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B6CC0); return;
            }
            0x802B6CC4 => {
                cyc += 4;
                n.r[3] = n.r[21];
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B6CD4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6cd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6CD4 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[3] = n.r[21];
                n.r[31] = 0xFFFFFFFF802B6CE8u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802B6CE8 => {
                cyc += 8;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEB54)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC15)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B6D2C;
                } else {
                    cur_pc = 0x802B6D08;
                }
            }
            0x802B6D08 => {
                cyc += 4;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x271C));
                n.r[18] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B6D18u64;
                n.fpu_s(1, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802B71DC; return;
            }
            0x802B6D18 => {
                cyc += 3;
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6DB0; return;
                } else {
                    cur_pc = 0x802B6D24;
                }
            }
            0x802B6D24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6DB0; return;
                } else {
                    cur_pc = 0x802B6D2C;
                }
            }
            0x802B6D2C => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC16)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B6D64;
                } else {
                    cur_pc = 0x802B6D40;
                }
            }
            0x802B6D40 => {
                cyc += 4;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2718));
                n.r[18] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6D50u64;
                n.fpu_s(0, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802B71DC; return;
            }
            0x802B6D50 => {
                cyc += 3;
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6DB0; return;
                } else {
                    cur_pc = 0x802B6D5C;
                }
            }
            0x802B6D5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6DB0; return;
                } else {
                    cur_pc = 0x802B6D64;
                }
            }
            0x802B6D64 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2714));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6D9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6D84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6D84 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6DB0;
                } else {
                    cur_pc = 0x802B6D94;
                }
            }
            0x802B6D94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802B6DB0;
                } else {
                    cur_pc = 0x802B6D9C;
                }
            }
            0x802B6D9C => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6DB0;
                } else {
                    cur_pc = 0x802B6DAC;
                }
            }
            0x802B6DAC => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802B6DB0;
            }
            0x802B6DB0 => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEB54)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.fpu_s(6, 0, 0, 0);
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B6DD4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B6DD4 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEB50)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802B6DE8u64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A7CB0; return;
            }
            0x802B6DE8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6E64; return;
                } else {
                    cur_pc = 0x802B6DF0;
                }
            }
            0x802B6DF0 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC23)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6E28; return;
                } else {
                    cur_pc = 0x802B6E04;
                }
            }
            0x802B6E04 => {
                cyc += 7;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2710));
                n.fpu_s(1, 0, 0, 2);
                n.fpu_mtc1(2, 0u32);
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6EB0; return;
                } else {
                    cur_pc = 0x802B6E20;
                }
            }
            0x802B6E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6EB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6E28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6e28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6E28 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC1C)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B6E64;
                } else {
                    cur_pc = 0x802B6E3C;
                }
            }
            0x802B6E3C => {
                cyc += 8;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x270C));
                n.r[1] = 0x3F800000u64;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6EB0;
                } else {
                    cur_pc = 0x802B6E5C;
                }
            }
            0x802B6E5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    cur_pc = 0x802B6EB0;
                } else {
                    cur_pc = 0x802B6E64;
                }
            }
            0x802B6E64 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2708));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6E9C;
                } else {
                    cur_pc = 0x802B6E84;
                }
            }
            0x802B6E84 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6EB0;
                } else {
                    cur_pc = 0x802B6E94;
                }
            }
            0x802B6E94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802B6EB0;
                } else {
                    cur_pc = 0x802B6E9C;
                }
            }
            0x802B6E9C => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B6EB0;
                } else {
                    cur_pc = 0x802B6EAC;
                }
            }
            0x802B6EAC => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802B6EB0;
            }
            0x802B6EB0 => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEB50)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.fpu_s(6, 0, 0, 0);
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802B6ED4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6ed4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6ED4 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B6EFC;
                } else {
                    cur_pc = 0x802B6EE0;
                }
            }
            0x802B6EE0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6EF4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B6EF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B6F10;
                } else {
                    cur_pc = 0x802B6EFC;
                }
            }
            0x802B6EFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6F10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B6F10 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B6F1C;
                } else {
                    cur_pc = 0x802B6F18;
                }
            }
            0x802B6F18 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B6F1C;
            }
            0x802B6F1C => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    cur_pc = 0x802B6F40;
                } else {
                    cur_pc = 0x802B6F24;
                }
            }
            0x802B6F24 => {
                cyc += 6;
                n.r[3] = 0xEu64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6F40;
                } else {
                    cur_pc = 0x802B6F3C;
                }
            }
            0x802B6F3C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B6F3C); return;
            }
            0x802B6F40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B6F54u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6f54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6F54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B6F5Cu64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802B6F5C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC15)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB5F)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                if b_taken {
                    cur_pc = 0x802B6FC4;
                } else {
                    cur_pc = 0x802B6F78;
                }
            }
            0x802B6F78 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC16)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FD8; return;
                } else {
                    cur_pc = 0x802B6F8C;
                }
            }
            0x802B6F8C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6FAC;
                } else {
                    cur_pc = 0x802B6F94;
                }
            }
            0x802B6F94 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    cur_pc = 0x802B6FA4;
                }
            }
            0x802B6FA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    cur_pc = 0x802B6FAC;
                }
            }
            0x802B6FAC => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    cur_pc = 0x802B6FBC;
                }
            }
            0x802B6FBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    cur_pc = 0x802B6FC4;
                }
            }
            0x802B6FC4 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    cur_pc = 0x802B6FD0;
                }
            }
            0x802B6FD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B6FEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B6FD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b6fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B6FD8 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (101i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B6FEC;
                } else {
                    cur_pc = 0x802B6FE8;
                }
            }
            0x802B6FE8 => {
                cyc += 2;
                n.r[9] = 0x64u64;
                cur_pc = 0x802B6FEC;
            }
            0x802B6FEC => {
                cyc += 12;
                n.fpu_mtc1(2, n.r[9] as u32);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_w(32, 2, 2);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE790)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.fpu_s(3, 2, 2, 4);
                n.r[31] = 0xFFFFFFFF802B701Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B701C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B7030 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7074; return;
                } else {
                    cur_pc = 0x802B7060;
                }
            }
            0x802B7060 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7084; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B7074; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7074(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7074 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B7084;
            }
            0x802B7084 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B70C0u64;
                n.r[23] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B70C0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B70E4;
                } else {
                    cur_pc = 0x802B70D4;
                }
            }
            0x802B70D4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B70F0; return;
                } else {
                    cur_pc = 0x802B70E4;
                }
            }
            0x802B70E4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFEB4C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B70F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b70f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B70F0 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB40)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x5u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7138u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802B7138 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEB44)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7158u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B7158 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B7168 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                cur_pc = 0x802B716C;
            }
            0x802B716C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B71A4; return;
                } else {
                    cur_pc = 0x802B717C;
                }
            }
            0x802B717C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B71A4; return;
                } else {
                    cur_pc = 0x802B718C;
                }
            }
            0x802B718C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B71A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B719C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b719c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B719C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2704));
                if b_taken {
                    cur_pc = 0x802B71B0;
                } else {
                    cur_pc = 0x802B71A4;
                }
            }
            0x802B71A4 => {
                cyc += 4;
                n.r[1] = 0x40C00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802B71B0;
            }
            0x802B71B0 => {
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
            0x802B71DC => {
                cyc += 3;
                n.r[19] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0x3F000000u64;
                cur_pc = 0x802B71E4;
            }
            0x802B71E4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[19] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B71F8;
                } else {
                    cur_pc = 0x802B71F4;
                }
            }
            0x802B71F4 => {
                cyc += 2;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B71F8;
            }
            0x802B71F8 => {
                cyc += 11;
                n.fpu_mtc1(2, n.r[19] as u32);
                n.r[19] = 0xF0u64;
                n.fpu_mtc1(4, n.r[19] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.fpu_s(3, 2, 2, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 2, 2, 4);
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x802B722C;
                } else {
                    cur_pc = 0x802B7224;
                }
            }
            0x802B7224 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 2, 2, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7230; return;
                } else {
                    cur_pc = 0x802B722C;
                }
            }
            0x802B722C => {
                cyc += 2;
                n.fpu_s(1, 2, 4, 2);
                n.cycles = cyc; n.pc = 0x802B7230; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7230 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B7240 => {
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
                n.r[3] = 0x3Cu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x2u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC1A)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802B72BC;
                } else {
                    cur_pc = 0x802B72A0;
                }
            }
            0x802B72A0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC1B)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802B72BC;
                } else {
                    cur_pc = 0x802B72B4;
                }
            }
            0x802B72B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2328u64;
                if b_taken {
                    cur_pc = 0x802B72C0;
                } else {
                    cur_pc = 0x802B72BC;
                }
            }
            0x802B72BC => {
                cyc += 2;
                n.r[2] = 0xC80u64;
                cur_pc = 0x802B72C0;
            }
            0x802B72C0 => {
                cyc += 7;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB58)) as i32 as i64 as u64;
                n.w16(n.r[3] as u32, n.r[2] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b72dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B72DC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B72F8u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802B72F8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B7308 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7324u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802B7324 => {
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

pub fn f_802b7340(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7340 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B73C0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802B73C0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B73CCu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b73cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B73CC => {
                cyc += 33;
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x15Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF38u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x15Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEA2u64;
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
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B744C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b744c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B744C => {
                cyc += 12;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B747Cu64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802B747C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B74B8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B74B8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B74CCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B74CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B74E0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B74E0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B74F4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b74f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B74F4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B750Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B750C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B7520u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B7520 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B7534u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B7534 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7544u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B7544 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B7558u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B7558 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B756Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b756c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B756C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x3u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x15Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEF32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B75EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b75ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B75EC => {
                cyc += 15;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CD), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CC), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x8u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7628u64;
                n.r[11] = 0x32C8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B7628 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x8u64;
                n.r[5] = 0x3Cu64;
                n.r[6] = 0x19u64;
                n.r[31] = 0xFFFFFFFF802B7640u64;
                n.r[7] = 0x19u64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B7640 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7650u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B7A88; return;
            }
            0x802B7650 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEF24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7688u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7688(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7688 => {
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
            0x802B76AC => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802B76B0;
            }
            0x802B76B0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802B76E8u64;
                n.r[5] = 0xCEu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802B76E8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B76F8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7740; return;
                } else {
                    cur_pc = 0x802B771C;
                }
            }
            0x802B771C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7740; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B772C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b772c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B772C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B7740;
                } else {
                    cur_pc = 0x802B773C;
                }
            }
            0x802B773C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B7740;
            }
            0x802B7740 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B7754 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x10D8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x10D4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7784u64;
                n.r[6] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B7784 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B778Cu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B778C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B77A0 => {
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
                n.cycles = cyc; n.pc = 0x802B77D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b77d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B77D0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802B7820;
            }
            0x802B7820 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B782Cu64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B782C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7834u64;
                n.cycles = cyc; n.pc = 0x802B8278; return;
            }
            0x802B7834 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7860u64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7860(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7860 => {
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
            0x802B78B0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[7] = 0x8u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B78E4u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802B78E4 => {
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

pub fn f_802b78f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B78F4 => {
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7930u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B7930 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7950u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802B7950 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B795Cu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B795C => {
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
            0x802B7980 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B7988; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7988(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7988 => {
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
                n.r[31] = 0xFFFFFFFF802B79BCu64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802B79BC => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B79D0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802B79D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B79D8u64;
                n.cycles = cyc; n.pc = 0x802B8424; return;
            }
            0x802B79D8 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[25] = 0x2BCu64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7A38u64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7a38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7A38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7A40u64;
                n.cycles = cyc; n.pc = 0x802B8278; return;
            }
            0x802B7A40 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7A6Cu64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B7A6C => {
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
            0x802B7A88 => {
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
                cur_pc = 0x802B7AB8;
            }
            0x802B7AB8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802B7ADCu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B78B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7adc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7ADC => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFEE70)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7B08u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802B7B08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B10u64;
                n.r[5] = 0xA4u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802B7B10 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B7B24;
                } else {
                    cur_pc = 0x802B7B1C;
                }
            }
            0x802B7B1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B24u64;
                n.cycles = cyc; n.pc = 0x802B7F98; return;
            }
            0x802B7B24 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802B7B3C;
                } else {
                    cur_pc = 0x802B7B34;
                }
            }
            0x802B7B34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B3Cu64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802B7B3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B44u64;
                n.cycles = cyc; n.pc = 0x802B8424; return;
            }
            0x802B7B44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B4Cu64;
                n.cycles = cyc; n.pc = 0x802B83B0; return;
            }
            0x802B7B4C => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802B7B68u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802B7B68 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x10CC)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7B88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B7B78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7b78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7B78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7B80u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802B7B80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B7B94;
                } else {
                    cur_pc = 0x802B7B88;
                }
            }
            0x802B7B88 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CC), n.r[9] as u8);
                cur_pc = 0x802B7B94;
            }
            0x802B7B94 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x1770u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7BACu64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B7BAC => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7BB8u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B7BB8 => {
                cyc += 5;
                n.r[1] = 0x442F0000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B7BCCu64;
                n.r[15] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B7BCC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x10CD)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B7BE8;
                } else {
                    cur_pc = 0x802B7BDC;
                }
            }
            0x802B7BDC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B7BE8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEF30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B7BE8 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7C00u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7c00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7C00 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[25] = 0x2BCu64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7C38u64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B7C38 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B7C7C;
                } else {
                    cur_pc = 0x802B7C60;
                }
            }
            0x802B7C60 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B7C74u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B7C74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B7C90;
                } else {
                    cur_pc = 0x802B7C7C;
                }
            }
            0x802B7C7C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B7C90u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B7C90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7C98u64;
                n.cycles = cyc; n.pc = 0x802B8278; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7c98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7C98 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D30)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x96u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B7CE4u64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B7CE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7CECu64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802B7CEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7CF4u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802B7CF4 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802B7D3C;
                } else {
                    cur_pc = 0x802B7D04;
                }
            }
            0x802B7D04 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B7D24u64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B7D24 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7D9C; return;
                } else {
                    cur_pc = 0x802B7D34;
                }
            }
            0x802B7D34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7EC0; return;
                } else {
                    cur_pc = 0x802B7D3C;
                }
            }
            0x802B7D3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7D44u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7d44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7D44 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B7D54u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CD), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B7D54 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B7D68;
                } else {
                    cur_pc = 0x802B7D64;
                }
            }
            0x802B7D64 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B7D68;
            }
            0x802B7D68 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B7D78;
                } else {
                    cur_pc = 0x802B7D74;
                }
            }
            0x802B7D74 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B7D78;
            }
            0x802B7D78 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B7D8C;
                } else {
                    cur_pc = 0x802B7D84;
                }
            }
            0x802B7D84 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B7D8C;
            }
            0x802B7D8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7E64; return;
                } else {
                    cur_pc = 0x802B7D94;
                }
            }
            0x802B7D94 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7E64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B7DA0; return;
                }
            }
            0x802B7D9C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802B7DA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7da0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7DA0 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CD), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B7DD4;
                } else {
                    cur_pc = 0x802B7DB8;
                }
            }
            0x802B7DB8 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B7DEC;
                } else {
                    cur_pc = 0x802B7DD4;
                }
            }
            0x802B7DD4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEF28)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEF2C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B7DEC;
            }
            0x802B7DEC => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7E14u64;
                n.r[8] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802B7E14 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CC), n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B7E3C;
                } else {
                    cur_pc = 0x802B7E2C;
                }
            }
            0x802B7E2C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7E4C; return;
                } else {
                    cur_pc = 0x802B7E34;
                }
            }
            0x802B7E34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7E4C; return;
                } else {
                    cur_pc = 0x802B7E3C;
                }
            }
            0x802B7E3C => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-49i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7E4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B7E48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7e48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7E48 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFCEu64;
                cur_pc = 0x802B7E4C;
            }
            0x802B7E4C => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B7E5Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802B8278; return;
            }
            0x802B7E5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7EC8; return;
                } else {
                    cur_pc = 0x802B7E64;
                }
            }
            0x802B7E64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7E6Cu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B7E6C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802B7E80u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2700));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B7E80 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x10D0), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B7E94u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802B7E94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B7E9Cu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802B7E9C => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B7EB8u64;
                n.r[24] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B7EB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B7EC8; return;
                } else {
                    cur_pc = 0x802B7EC0;
                }
            }
            0x802B7EC0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x10CD), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B7EC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7ec8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7EC8 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF1C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEF20)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802B7F44u64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7f44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7F44 => {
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
            0x802B7F98 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802B7FA8u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B80D8; return;
            }
            0x802B7FA8 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEF32)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802B7FC8;
                } else {
                    cur_pc = 0x802B7FBC;
                }
            }
            0x802B7FBC => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B80AC; return;
                } else {
                    cur_pc = 0x802B7FC8;
                }
            }
            0x802B7FC8 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B80AC; return;
                } else {
                    cur_pc = 0x802B7FD8;
                }
            }
            0x802B7FD8 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFEF32)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B7FECu64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b7fec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B7FEC => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (15i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B80AC; return;
                } else {
                    cur_pc = 0x802B7FFC;
                }
            }
            0x802B7FFC => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x8u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B8028u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

