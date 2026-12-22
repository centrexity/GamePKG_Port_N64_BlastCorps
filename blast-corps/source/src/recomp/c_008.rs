// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801F7028 {
            if v_pc < 0x801F67E4 {
                if v_pc < 0x801F63E0 {
                    if v_pc < 0x801F6200 {
                        if v_pc >= 0x801F601C && v_pc <= 0x801F60A0 { f_801f601c(n); }
                        else                         if v_pc >= 0x801F60B4 && v_pc <= 0x801F6144 { f_801f60b4(n); }
                        else                         if v_pc >= 0x801F614C && v_pc <= 0x801F61C8 { f_801f614c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F6200 && v_pc <= 0x801F6264 { f_801f6200(n); }
                        else                         if v_pc >= 0x801F62A0 && v_pc <= 0x801F6338 { f_801f62a0(n); }
                        else                         if v_pc >= 0x801F6348 && v_pc <= 0x801F63A8 { f_801f6348(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F6574 {
                        if v_pc >= 0x801F63E0 && v_pc <= 0x801F644C { f_801f63e0(n); }
                        else                         if v_pc >= 0x801F6450 && v_pc <= 0x801F64CC { f_801f6450(n); }
                        else                         if v_pc >= 0x801F64D0 && v_pc <= 0x801F6568 { f_801f64d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F6574 && v_pc <= 0x801F6610 { f_801f6574(n); }
                        else                         if v_pc >= 0x801F661C && v_pc <= 0x801F66B8 { f_801f661c(n); }
                        else                         if v_pc >= 0x801F66C0 && v_pc <= 0x801F6750 { f_801f66c0(n); }
                        else                         if v_pc >= 0x801F6754 && v_pc <= 0x801F67D0 { f_801f6754(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F6BD0 {
                    if v_pc < 0x801F698C {
                        if v_pc >= 0x801F67E4 && v_pc <= 0x801F686C { f_801f67e4(n); }
                        else                         if v_pc >= 0x801F687C && v_pc <= 0x801F687C { f_801f687c(n); }
                        else                         if v_pc >= 0x801F68FC && v_pc <= 0x801F6988 { f_801f68fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F698C && v_pc <= 0x801F69F8 { f_801f698c(n); }
                        else                         if v_pc >= 0x801F6A00 && v_pc <= 0x801F6A80 { f_801f6a00(n); }
                        else                         if v_pc >= 0x801F6A88 && v_pc <= 0x801F6AF4 { f_801f6a88(n); }
                        else                         if v_pc >= 0x801F6B30 && v_pc <= 0x801F6BBC { f_801f6b30(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F6DB8 {
                        if v_pc >= 0x801F6BD0 && v_pc <= 0x801F6C24 { f_801f6bd0(n); }
                        else                         if v_pc >= 0x801F6C5C && v_pc <= 0x801F6D04 { f_801f6c5c(n); }
                        else                         if v_pc >= 0x801F6D0C && v_pc <= 0x801F6D90 { f_801f6d0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F6DB8 && v_pc <= 0x801F6E44 { f_801f6db8(n); }
                        else                         if v_pc >= 0x801F6E54 && v_pc <= 0x801F6ED4 { f_801f6e54(n); }
                        else                         if v_pc >= 0x801F6EDC && v_pc <= 0x801F6F74 { f_801f6edc(n); }
                        else                         if v_pc >= 0x801F6F80 && v_pc <= 0x801F6FF0 { f_801f6f80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801F78A8 {
                if v_pc < 0x801F7454 {
                    if v_pc < 0x801F71FC {
                        if v_pc >= 0x801F7028 && v_pc <= 0x801F70B4 { f_801f7028(n); }
                        else                         if v_pc >= 0x801F70D4 && v_pc <= 0x801F7154 { f_801f70d4(n); }
                        else                         if v_pc >= 0x801F717C && v_pc <= 0x801F71CC { f_801f717c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F71FC && v_pc <= 0x801F7270 { f_801f71fc(n); }
                        else                         if v_pc >= 0x801F728C && v_pc <= 0x801F731C { f_801f728c(n); }
                        else                         if v_pc >= 0x801F7330 && v_pc <= 0x801F7374 { f_801f7330(n); }
                        else                         if v_pc >= 0x801F73A0 && v_pc <= 0x801F7438 { f_801f73a0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F7644 {
                        if v_pc >= 0x801F7454 && v_pc <= 0x801F74D8 { f_801f7454(n); }
                        else                         if v_pc >= 0x801F7500 && v_pc <= 0x801F7594 { f_801f7500(n); }
                        else                         if v_pc >= 0x801F75A4 && v_pc <= 0x801F7620 { f_801f75a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F7644 && v_pc <= 0x801F76D0 { f_801f7644(n); }
                        else                         if v_pc >= 0x801F76E4 && v_pc <= 0x801F777C { f_801f76e4(n); }
                        else                         if v_pc >= 0x801F7780 && v_pc <= 0x801F7818 { f_801f7780(n); }
                        else                         if v_pc >= 0x801F7824 && v_pc <= 0x801F7860 { f_801f7824(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F7C64 {
                    if v_pc < 0x801F7A44 {
                        if v_pc >= 0x801F78A8 && v_pc <= 0x801F7924 { f_801f78a8(n); }
                        else                         if v_pc >= 0x801F792C && v_pc <= 0x801F79AC { f_801f792c(n); }
                        else                         if v_pc >= 0x801F79B4 && v_pc <= 0x801F79F0 { f_801f79b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F7A44 && v_pc <= 0x801F7AB0 { f_801f7a44(n); }
                        else                         if v_pc >= 0x801F7AE8 && v_pc <= 0x801F7B1C { f_801f7ae8(n); }
                        else                         if v_pc >= 0x801F7B94 && v_pc <= 0x801F7BBC { f_801f7b94(n); }
                        else                         if v_pc >= 0x801F7BE0 && v_pc <= 0x801F7C3C { f_801f7be0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F7E3C {
                        if v_pc >= 0x801F7C64 && v_pc <= 0x801F7CF4 { f_801f7c64(n); }
                        else                         if v_pc >= 0x801F7D04 && v_pc <= 0x801F7D84 { f_801f7d04(n); }
                        else                         if v_pc >= 0x801F7DA0 && v_pc <= 0x801F7E34 { f_801f7da0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F7E3C && v_pc <= 0x801F7E74 { f_801f7e3c(n); }
                        else                         if v_pc >= 0x801F7EA0 && v_pc <= 0x801F7F28 { f_801f7ea0(n); }
                        else                         if v_pc >= 0x801F7F38 && v_pc <= 0x801F7FDC { f_801f7f38(n); }
                        else                         if v_pc >= 0x801F7FE4 && v_pc <= 0x801F7FF4 { f_801f7fe4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801F601C || nxt > 0x801F7FF4 { return; }
    }
}

pub fn f_801f601c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F601C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6030u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F6030 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6040u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x23)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FCD4; return;
            }
            0x801F6040 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x801F6054;
                } else {
                    cur_pc = 0x801F6048;
                }
            }
            0x801F6048 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x801F6074;
                } else {
                    cur_pc = 0x801F6054;
                }
            }
            0x801F6054 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[25] = n.r[24] & 0x1u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6070;
                } else {
                    cur_pc = 0x801F6064;
                }
            }
            0x801F6064 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801F6074;
                } else {
                    cur_pc = 0x801F6070;
                }
            }
            0x801F6070 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x801F6074;
            }
            0x801F6074 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F60B4; return;
                } else {
                    cur_pc = 0x801F6080;
                }
            }
            0x801F6080 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF258)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF250)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF224)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F60A0u64;
                n.r[7] = 0x19Eu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F60A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F60B4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f60b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F60B4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F60C8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC8), n.r[14] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F60F0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FCD4; return;
            }
            0x801F60F0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x801F6104;
                } else {
                    cur_pc = 0x801F60F8;
                }
            }
            0x801F60F8 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x801F611C;
                } else {
                    cur_pc = 0x801F6104;
                }
            }
            0x801F6104 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[25] = n.r[24] & 0x1u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x801F611C;
                } else {
                    cur_pc = 0x801F6114;
                }
            }
            0x801F6114 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                cur_pc = 0x801F611C;
            }
            0x801F611C => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6144;
                } else {
                    cur_pc = 0x801F6128;
                }
            }
            0x801F6128 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6140u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80203350; return;
            }
            0x801F6140 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                cur_pc = 0x801F6144;
            }
            0x801F6144 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F614Cu64;
                n.cycles = cyc; n.pc = 0x8028A370; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f614c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F614C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6160 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB698)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0x4E420000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0xE00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0x4345u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801F61B8u64;
                n.r[5] = 0x3031u64;
                n.cycles = cyc; n.pc = 0x80203510; return;
            }
            0x801F61B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F61C8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0x4E420000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0x4345u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801F6200u64;
                n.r[5] = 0x3031u64;
                n.cycles = cyc; n.pc = 0x80203CC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6200(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6200 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6210 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8B20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[6] = n.r32((n.r[25] as u32).wrapping_sub(0x49C)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[25] as u32).wrapping_sub(0x498)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFB6A)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801F6250u64;
                n.r[7] = ((n.r[25] as u32).wrapping_add(0xFFFFFB6E)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203CC0; return;
            }
            0x801F6250 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6264 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                let b_taken = n.r[8] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F62E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F62A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f62a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F62A0 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF268)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F62BCu64;
                n.r[5] = n.r8(n.r[11] as u32) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F62BC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x100u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801F62E0;
                } else {
                    cur_pc = 0x801F62D0;
                }
            }
            0x801F62D0 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F62A0; return; }
                    cur_pc = 0x801F62A0;
                } else {
                    cur_pc = 0x801F62E0;
                }
            }
            0x801F62E0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F62ECu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF270)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F62EC => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F6308;
                } else {
                    cur_pc = 0x801F62FC;
                }
            }
            0x801F62FC => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6308u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x801F75A4; return;
            }
            0x801F6308 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6338;
                } else {
                    cur_pc = 0x801F6318;
                }
            }
            0x801F6318 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x400000u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F644C; return;
                } else {
                    cur_pc = 0x801F6330;
                }
            }
            0x801F6330 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F644C; return;
                } else {
                    cur_pc = 0x801F6338;
                }
            }
            0x801F6338 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3B4C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6358; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6348; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6348 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x5D9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F63FC; return;
                } else {
                    cur_pc = 0x801F6358;
                }
            }
            0x801F6358 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x801F635C;
            }
            0x801F635C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F63A8;
                } else {
                    cur_pc = 0x801F636C;
                }
            }
            0x801F636C => {
                cyc += 15;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4950), n.r[15] as u8);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[9] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4120), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F63E0; return;
                } else {
                    cur_pc = 0x801F63A8;
                }
            }
            0x801F63A8 => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x4120)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4950), n.r[11] as u8);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4950)) as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x801F63E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f63e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F63E0 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x100u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F635C; return;
                } else {
                    cur_pc = 0x801F63F4;
                }
            }
            0x801F63F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6534; return;
                } else {
                    cur_pc = 0x801F63FC;
                }
            }
            0x801F63FC => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F642C;
                } else {
                    cur_pc = 0x801F640C;
                }
            }
            0x801F640C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6424u64;
                n.r[7] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802042D0; return;
            }
            0x801F6424 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6534; return;
                } else {
                    cur_pc = 0x801F642C;
                }
            }
            0x801F642C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6444u64;
                n.r[7] = 0x100u64;
                n.cycles = cyc; n.pc = 0x80204410; return;
            }
            0x801F6444 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6534; return;
                } else {
                    cur_pc = 0x801F644C;
                }
            }
            0x801F644C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x801F6450; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6450(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6450 => {
                cyc += 17;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB698)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0x4E420000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0x4345u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF801F6494u64;
                n.r[5] = 0x3031u64;
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x801F6494 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801F64C0;
                } else {
                    cur_pc = 0x801F64B0;
                }
            }
            0x801F64B0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F6450; return; }
                    cur_pc = 0x801F6450;
                } else {
                    cur_pc = 0x801F64C0;
                }
            }
            0x801F64C0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6534; return;
                } else {
                    cur_pc = 0x801F64CC;
                }
            }
            0x801F64CC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x801F64D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f64d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F64D0 => {
                cyc += 14;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4968)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF801F6508u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8020480C; return;
            }
            0x801F6508 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x801F6534;
                } else {
                    cur_pc = 0x801F6524;
                }
            }
            0x801F6524 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F64D0; return; }
                    cur_pc = 0x801F64D0;
                } else {
                    cur_pc = 0x801F6534;
                }
            }
            0x801F6534 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801F655C;
                } else {
                    cur_pc = 0x801F6540;
                }
            }
            0x801F6540 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x801F655C;
                } else {
                    cur_pc = 0x801F654C;
                }
            }
            0x801F654C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6558u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x801F76E4; return;
            }
            0x801F6558 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                cur_pc = 0x801F655C;
            }
            0x801F655C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F65B0; return;
                } else {
                    cur_pc = 0x801F6568;
                }
            }
            0x801F6568 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F65B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6574; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6574(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6574 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF801F6580u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F6BD0; return;
            }
            0x801F6580 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF87560000u64;
                n.r[1] = n.r[1] | 0x9AB6u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F65A4;
                } else {
                    cur_pc = 0x801F6594;
                }
            }
            0x801F6594 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFCD070000u64;
                n.r[1] = n.r[1] | 0x6AECu64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F65B0;
                } else {
                    cur_pc = 0x801F65A4;
                }
            }
            0x801F65A4 => {
                cyc += 4;
                n.r[15] = 0x60000u64;
                n.r[15] = n.r[15] | 0xE382u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                cur_pc = 0x801F65B0;
            }
            0x801F65B0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F65C4 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                let b_taken = n.r[11] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F661C; return;
                } else {
                    cur_pc = 0x801F6610;
                }
            }
            0x801F6610 => {
                cyc += 3;
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF801F661Cu64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x801F75A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f661c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F661C => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F66C0; return;
                } else {
                    cur_pc = 0x801F662C;
                }
            }
            0x801F662C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F67A8; return;
                } else {
                    cur_pc = 0x801F6640;
                }
            }
            0x801F6640 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F6678;
                } else {
                    cur_pc = 0x801F6650;
                }
            }
            0x801F6650 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[11] as u32) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4950), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x801F669C;
                } else {
                    cur_pc = 0x801F6678;
                }
            }
            0x801F6678 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x4950)) as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[13] as u8);
                cur_pc = 0x801F669C;
            }
            0x801F669C => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F6640; return; }
                    cur_pc = 0x801F6640;
                } else {
                    cur_pc = 0x801F66B8;
                }
            }
            0x801F66B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F67A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F66C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f66c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F66C0 => {
                cyc += 17;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB698)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0x4E420000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0x4345u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801F6704u64;
                n.r[5] = 0x3031u64;
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x801F6704 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6750;
                } else {
                    cur_pc = 0x801F6714;
                }
            }
            0x801F6714 => {
                cyc += 14;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4968)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F674Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8020480C; return;
            }
            0x801F674C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                cur_pc = 0x801F6750;
            }
            0x801F6750 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x801F6754; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6754(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6754 => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[8] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2C8)) as i32 as i64 as u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF801F6794u64;
                n.r[6] = n.r[12];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F6794 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (14i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F6754; return; }
                    cur_pc = 0x801F6754;
                } else {
                    cur_pc = 0x801F67A8;
                }
            }
            0x801F67A8 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801F67D0;
                } else {
                    cur_pc = 0x801F67B4;
                }
            }
            0x801F67B4 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801F67D0;
                } else {
                    cur_pc = 0x801F67C0;
                }
            }
            0x801F67C0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F67CCu64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x801F76E4; return;
            }
            0x801F67CC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                cur_pc = 0x801F67D0;
            }
            0x801F67D0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f67e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F67E4 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7408)) as u64;
                n.r[25] = n.r[24] & n.r[1];
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4F70)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[15] as u8);
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AE0; return;
                } else {
                    cur_pc = 0x801F6838;
                }
            }
            0x801F6838 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    cur_pc = 0x801F686C;
                } else {
                    cur_pc = 0x801F684C;
                }
            }
            0x801F684C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF320)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF308)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2DC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F686Cu64;
                n.r[7] = 0x25Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F686C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6960; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F687C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f687c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F687C => {
                cyc += 33;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4B82)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4F70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4F70), n.r[14] as u16);
                n.r[24] = n.r16(n.r[11] as u32) as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[24] ^ 0x55AAu64;
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.cycles = cyc; n.pc = 0x801F68FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f68fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F68FC => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[7] as u32) >> 3) as i32 as i64 as u64;
                n.r[7] = n.r[25];
                n.r[6] = n.r16((n.r[6] as u32).wrapping_add(0x4F70)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[31] = 0xFFFFFFFF801F6930u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F6930 => {
                cyc += 10;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) >> 3) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF801F6958u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204C10; return;
            }
            0x801F6958 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AE0; return;
                } else {
                    cur_pc = 0x801F6960;
                }
            }
            0x801F6960 => {
                cyc += 10;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) >> 3) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF801F6988u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802050F0; return;
            }
            0x801F6988 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.cycles = cyc; n.pc = 0x801F698C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f698c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F698C => {
                cyc += 10;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F69D4;
                } else {
                    cur_pc = 0x801F69B4;
                }
            }
            0x801F69B4 => {
                cyc += 6;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F69D4;
                } else {
                    cur_pc = 0x801F69CC;
                }
            }
            0x801F69CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F69D8;
                } else {
                    cur_pc = 0x801F69D4;
                }
            }
            0x801F69D4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801F69D8;
            }
            0x801F69D8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AC0; return;
                } else {
                    cur_pc = 0x801F69E0;
                }
            }
            0x801F69E0 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AC0; return;
                } else {
                    cur_pc = 0x801F69F0;
                }
            }
            0x801F69F0 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AC0; return;
                } else {
                    cur_pc = 0x801F69F8;
                }
            }
            0x801F69F8 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6AC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6A00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6a00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6A00 => {
                cyc += 33;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4B82)) as u64;
                n.r[15] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[8] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x4F70)) as u64;
                n.r[15] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4F70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), n.r[11] as u16);
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF348)) as i32 as i64 as u64;
                n.r[10] = n.r[7] ^ 0x55AAu64;
                n.r[7] = n.r[10];
                n.r[6] = n.r16(n.r[9] as u32) as u64;
                cur_pc = 0x801F6A80;
            }
            0x801F6A80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F6A88u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6a88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6A88 => {
                cyc += 11;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4F70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[25] = n.r16(n.r[13] as u32) as u64;
                n.r[12] = n.r[24] ^ 0x55AAu64;
                let b_taken = n.r[12] == n.r[25];
                if b_taken {
                    cur_pc = 0x801F6AC0;
                } else {
                    cur_pc = 0x801F6AB4;
                }
            }
            0x801F6AB4 => {
                cyc += 4;
                n.r[9] = 0x60000u64;
                n.r[9] = n.r[9] | 0xE382u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                cur_pc = 0x801F6AC0;
            }
            0x801F6AC0 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (2i64) { 1 } else { 0 };
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x47), n.r[11] as u8);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F698C; return;
                } else {
                    cur_pc = 0x801F6AE0;
                }
            }
            0x801F6AE0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6AF4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7408)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6B50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6B30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6b30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6B30 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x400000u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F6B6C;
                } else {
                    cur_pc = 0x801F6B48;
                }
            }
            0x801F6B48 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6B6C;
                } else {
                    cur_pc = 0x801F6B50;
                }
            }
            0x801F6B50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0x3Fu64;
                n.r[31] = 0xFFFFFFFF801F6B64u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204C10; return;
            }
            0x801F6B64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F6BBC;
                } else {
                    cur_pc = 0x801F6B6C;
                }
            }
            0x801F6B6C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF35C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6B80u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F6B80 => {
                cyc += 14;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x20u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4968)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801F6BB8u64;
                n.r[7] = 0xDE0u64;
                n.cycles = cyc; n.pc = 0x8020480C; return;
            }
            0x801F6BB8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                cur_pc = 0x801F6BBC;
            }
            0x801F6BBC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6bd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6BD0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7408)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x801F6C24;
                } else {
                    cur_pc = 0x801F6C08;
                }
            }
            0x801F6C08 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0x3Fu64;
                n.r[31] = 0xFFFFFFFF801F6C1Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802050F0; return;
            }
            0x801F6C1C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6C90; return;
                } else {
                    cur_pc = 0x801F6C24;
                }
            }
            0x801F6C24 => {
                cyc += 14;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x20u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4968)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF801F6C5Cu64;
                n.r[7] = 0xDE0u64;
                n.cycles = cyc; n.pc = 0x8020480C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6c5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6C5C => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[2] as u32);
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF374)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6C90u64;
                n.r[7] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F6C90 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6CA4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D30; return;
                } else {
                    cur_pc = 0x801F6CCC;
                }
            }
            0x801F6CCC => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D18; return;
                } else {
                    cur_pc = 0x801F6CF4;
                }
            }
            0x801F6CF4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D18; return;
                } else {
                    cur_pc = 0x801F6CFC;
                }
            }
            0x801F6CFC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D18; return;
                } else {
                    cur_pc = 0x801F6D04;
                }
            }
            0x801F6D04 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6D0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6d0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6D0C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                cur_pc = 0x801F6D18;
            }
            0x801F6D18 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6CCC; return;
                } else {
                    cur_pc = 0x801F6D30;
                }
            }
            0x801F6D30 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = 0x1u64;
                n.r[14] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x880)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x801F6D5C;
                } else {
                    cur_pc = 0x801F6D4C;
                }
            }
            0x801F6D4C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6D5Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x801F75A4; return;
            }
            0x801F6D5C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6E00; return;
                } else {
                    cur_pc = 0x801F6D6C;
                }
            }
            0x801F6D6C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6E94; return;
                } else {
                    cur_pc = 0x801F6D80;
                }
            }
            0x801F6D80 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6DB8; return;
                } else {
                    cur_pc = 0x801F6D90;
                }
            }
            0x801F6D90 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3B48)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4950), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6DDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6DB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6db8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6DB8 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x4950)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3B48), n.r[25] as u8);
                cur_pc = 0x801F6DDC;
            }
            0x801F6DDC => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6D80; return;
                } else {
                    cur_pc = 0x801F6DF8;
                }
            }
            0x801F6DF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6E94; return;
                } else {
                    cur_pc = 0x801F6E00;
                }
            }
            0x801F6E00 => {
                cyc += 17;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB698)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0x4E420000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0x4345u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF801F6E44u64;
                n.r[5] = 0x3031u64;
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x801F6E44 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6E94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6E54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6e54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6E54 => {
                cyc += 15;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4968)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF801F6E90u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020480C; return;
            }
            0x801F6E90 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                cur_pc = 0x801F6E94;
            }
            0x801F6E94 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6EC0;
                } else {
                    cur_pc = 0x801F6EA0;
                }
            }
            0x801F6EA0 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801F6EC0;
                } else {
                    cur_pc = 0x801F6EAC;
                }
            }
            0x801F6EAC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6EBCu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x801F76E4; return;
            }
            0x801F6EBC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                cur_pc = 0x801F6EC0;
            }
            0x801F6EC0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6ED4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F6EDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6edc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6EDC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8B20)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[6] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6F08u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.cycles = cyc; n.pc = 0x802053F0; return;
            }
            0x801F6F08 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F6F18 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x72D8), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                cur_pc = 0x801F6F30;
            }
            0x801F6F30 => {
                cyc += 12;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[15] = n.r[5] | 0x11u64;
                n.r[5] = n.r[15];
                n.r[24] = n.r[5] | n.r[1];
                n.r[5] = n.r[24];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6F60u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801F6F60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6F74u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F6F74 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6F8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F6F80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f6f80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F6F80 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                cur_pc = 0x801F6F8C;
            }
            0x801F6F8C => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801F6FA8;
                } else {
                    cur_pc = 0x801F6F98;
                }
            }
            0x801F6F98 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6F30; return;
                } else {
                    cur_pc = 0x801F6FA8;
                }
            }
            0x801F6FA8 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F724C; return;
                } else {
                    cur_pc = 0x801F6FB8;
                }
            }
            0x801F6FB8 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xE)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF89C0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8B20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F6FF0u64;
                n.r[6] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802E2340; return;
            }
            0x801F6FF0 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8AD0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8B20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7028u64;
                n.r[6] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802E2340; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7028 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7630), 0u64 as u8);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x74E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x752C), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7530)) as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) >> 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) >> 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF89C0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                cur_pc = 0x801F70A8;
            }
            0x801F70A8 => {
                cyc += 3;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F70B4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801F7410; return;
            }
            0x801F70B4 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8AD0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F70D4u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F7410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f70d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F70D4 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801F70E8;
                } else {
                    cur_pc = 0x801F70E0;
                }
            }
            0x801F70E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x2Eu64;
                if b_taken {
                    cur_pc = 0x801F70EC;
                } else {
                    cur_pc = 0x801F70E8;
                }
            }
            0x801F70E8 => {
                cyc += 2;
                n.r[16] = 0x20u64;
                cur_pc = 0x801F70EC;
            }
            0x801F70EC => {
                cyc += 26;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8AD0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF89C0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF38C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[7] = n.r[16];
                n.r[31] = 0xFFFFFFFF801F7154u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801F7154 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF39C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F717Cu64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f717c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F717C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (99i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F71BC;
                } else {
                    cur_pc = 0x801F718C;
                }
            }
            0x801F718C => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF3A0)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[31] = 0xFFFFFFFF801F71BCu64;
                n.r[6] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801F71BC => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (9i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F71FC; return;
                } else {
                    cur_pc = 0x801F71CC;
                }
            }
            0x801F71CC => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF3A4)) as i32 as i64 as u64;
                n.r[4] = n.r[24];
                n.r[31] = 0xFFFFFFFF801F71FCu64;
                n.r[6] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f71fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F71FC => {
                cyc += 21;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3B78), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x72D8), n.r[14] as u32);
                cur_pc = 0x801F724C;
            }
            0x801F724C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6F30; return;
                } else {
                    cur_pc = 0x801F7260;
                }
            }
            0x801F7260 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F72AC; return;
                } else {
                    cur_pc = 0x801F7270;
                }
            }
            0x801F7270 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF3AC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF3A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F728Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f728c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F728C => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8740)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x418), n.r[25] as u32);
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x801F72B0;
                } else {
                    cur_pc = 0x801F72AC;
                }
            }
            0x801F72AC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x801F72B0;
            }
            0x801F72B0 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[15] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F72DC;
                } else {
                    cur_pc = 0x801F72D4;
                }
            }
            0x801F72D4 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F72DC;
            }
            0x801F72DC => {
                cyc += 16;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x210), n.r[24] as u16);
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x208), n.r[8] as u16);
                n.r[5] = n.r[5] | 0xEu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F731Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801F731C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801F7330u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7330 => {
                cyc += 8;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7110)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF3B8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F90)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) >= 0;
                n.r[9] = ((n.r[6] as i32) >> 5) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F7358;
                } else {
                    cur_pc = 0x801F7350;
                }
            }
            0x801F7350 => {
                cyc += 3;
                n.r[1] = ((n.r[6] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 5) as i64 as u64;
                cur_pc = 0x801F7358;
            }
            0x801F7358 => {
                cyc += 3;
                n.r[6] = n.r[9];
                let b_taken = (n.r[6] as i64) >= 0;
                n.r[14] = ((n.r[6] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F736C;
                } else {
                    cur_pc = 0x801F7364;
                }
            }
            0x801F7364 => {
                cyc += 3;
                n.r[1] = ((n.r[6] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x801F736C;
            }
            0x801F736C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F7374u64;
                n.r[6] = n.r[14];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801F7374 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF9F90)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x3E0), n.r[15] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF3C8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F73A0u64;
                n.r[6] = 0xEu64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f73a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F73A0 => {
                cyc += 23;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x3FC), n.r[13] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF3E0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x124), n.r[10] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1080)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.r[2] = 0xFFFFFFFF80220000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = if 0u64 < n.r[2] { 1 } else { 0 };
                n.r[2] = n.r[9];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F73FC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80220000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x72D8)) as i32 as i64 as u64;
                n.r[14] = if 0u64 < n.r[2] { 1 } else { 0 };
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[14];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F7410 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7428u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F7428 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F74A0; return;
                } else {
                    cur_pc = 0x801F7438;
                }
            }
            0x801F7438 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[1] = if (n.r[8] as i64) < (69i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7468; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7454; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7454 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x3FE4)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[25] as u32, n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x801F747C;
                } else {
                    cur_pc = 0x801F7468;
                }
            }
            0x801F7468 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0x2Du64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[10] as u8);
                cur_pc = 0x801F747C;
            }
            0x801F747C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7490u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F7490 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7438; return;
                } else {
                    cur_pc = 0x801F74A0;
                }
            }
            0x801F74A0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F74B0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F74C8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F74C8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7594; return;
                } else {
                    cur_pc = 0x801F74D8;
                }
            }
            0x801F74D8 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC01C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[8] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7538; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7500; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7500 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (69i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x801F7538;
                } else {
                    cur_pc = 0x801F7514;
                }
            }
            0x801F7514 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3FE4)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F7500; return; }
                    cur_pc = 0x801F7500;
                } else {
                    cur_pc = 0x801F7538;
                }
            }
            0x801F7538 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x45u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F755C;
                } else {
                    cur_pc = 0x801F7548;
                }
            }
            0x801F7548 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[11] as u32, n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x801F7570;
                } else {
                    cur_pc = 0x801F755C;
                }
            }
            0x801F755C => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = 0xFu64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[13] as u8);
                cur_pc = 0x801F7570;
            }
            0x801F7570 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7584u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F7584 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F74D8; return;
                } else {
                    cur_pc = 0x801F7594;
                }
            }
            0x801F7594 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f75a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F75A4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x7F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 7) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x801F75CC;
            }
            0x801F75CC => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x28), 0u64 as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x28)) as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_sub(0x4), n.r[10] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F75CC; return; }
                    cur_pc = 0x801F75CC;
                } else {
                    cur_pc = 0x801F760C;
                }
            }
            0x801F760C => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7698; return;
                } else {
                    cur_pc = 0x801F761C;
                }
            }
            0x801F761C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x801F7620;
            }
            0x801F7620 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 7) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F766C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7644; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7644 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7650u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205790; return;
            }
            0x801F7650 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[9] as u8);
                cur_pc = 0x801F766C;
            }
            0x801F766C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7620; return;
                } else {
                    cur_pc = 0x801F7680;
                }
            }
            0x801F7680 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F761C; return;
                } else {
                    cur_pc = 0x801F7698;
                }
            }
            0x801F7698 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x801F769C;
            }
            0x801F769C => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x28)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_sub(0x4), n.r[24] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F769C; return; }
                    cur_pc = 0x801F769C;
                } else {
                    cur_pc = 0x801F76D0;
                }
            }
            0x801F76D0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f76e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F76E4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x7F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 7) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x801F770C;
            }
            0x801F770C => {
                cyc += 23;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_sub(0x4)) as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x30), n.r[12] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x2C), 0u64 as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x2C)) as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_sub(0x4), n.r[25] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                cur_pc = 0x801F7764;
            }
            0x801F7764 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F770C; return; }
                    cur_pc = 0x801F770C;
                } else {
                    cur_pc = 0x801F776C;
                }
            }
            0x801F776C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F77F8; return;
                } else {
                    cur_pc = 0x801F777C;
                }
            }
            0x801F777C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.cycles = cyc; n.pc = 0x801F7780; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7780(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7780 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 7) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801F77CC;
                } else {
                    cur_pc = 0x801F77A4;
                }
            }
            0x801F77A4 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F77B0u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205790; return;
            }
            0x801F77B0 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.w8(n.r[14] as u32, n.r[24] as u8);
                cur_pc = 0x801F77CC;
            }
            0x801F77CC => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F7780; return; }
                    cur_pc = 0x801F7780;
                } else {
                    cur_pc = 0x801F77E0;
                }
            }
            0x801F77E0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F777C; return;
                } else {
                    cur_pc = 0x801F77F8;
                }
            }
            0x801F77F8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x801F77FC;
            }
            0x801F77FC => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x2C)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x30)) as u64;
                let b_taken = n.r[13] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7824; return;
                } else {
                    cur_pc = 0x801F7818;
                }
            }
            0x801F7818 => {
                cyc += 3;
                n.r[2] = 0x60000u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[2] | 0xE382u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F783C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7824; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7824 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F77FC; return;
                } else {
                    cur_pc = 0x801F7838;
                }
            }
            0x801F7838 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x801F783C;
            }
            0x801F783C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F7850 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x801F7860;
            }
            0x801F7860 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44DC), n.r[10] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x71C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                n.cycles = cyc; n.pc = 0x801F78A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f78a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F78A8 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x5060)) as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7980; return;
                } else {
                    cur_pc = 0x801F78C4;
                }
            }
            0x801F78C4 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7980; return;
                } else {
                    cur_pc = 0x801F78D8;
                }
            }
            0x801F78D8 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F7920;
                } else {
                    cur_pc = 0x801F7900;
                }
            }
            0x801F7900 => {
                cyc += 6;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F7920;
                } else {
                    cur_pc = 0x801F7918;
                }
            }
            0x801F7918 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F7924;
                } else {
                    cur_pc = 0x801F7920;
                }
            }
            0x801F7920 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801F7924;
            }
            0x801F7924 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7980; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F792C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f792c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F792C => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[25] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = n.r[25] | 0x8u64;
                n.r[15] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[9] | n.r[15];
                n.r[24] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF801F7964u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801F7964 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801F7978u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F7978 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F7988;
                } else {
                    cur_pc = 0x801F7980;
                }
            }
            0x801F7980 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F7988u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F8354; return;
            }
            0x801F7988 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F78A8; return;
                } else {
                    cur_pc = 0x801F799C;
                }
            }
            0x801F799C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                cur_pc = 0x801F79A4;
            }
            0x801F79A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F79ACu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F7F74; return;
            }
            0x801F79AC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7D70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F79B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f79b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F79B4 => {
                cyc += 14;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x4EF0)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7D70; return;
                } else {
                    cur_pc = 0x801F79EC;
                }
            }
            0x801F79EC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                cur_pc = 0x801F79F0;
            }
            0x801F79F0 => {
                cyc += 21;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x5060)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                let b_taken = n.r[24] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7BBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7A44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7a44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7A44 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x4EF0)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7BBC; return;
                } else {
                    cur_pc = 0x801F7A74;
                }
            }
            0x801F7A74 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x80u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F7AB0;
                } else {
                    cur_pc = 0x801F7AA0;
                }
            }
            0x801F7AA0 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[15] as u32).wrapping_add(0x91)) as u64;
                n.r[1] = if (n.r[13] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7BBC; return;
                } else {
                    cur_pc = 0x801F7AB0;
                }
            }
            0x801F7AB0 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[11] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7AE8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7ae8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7AE8 => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF9FD0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7B1Cu64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801F7B1C => {
                cyc += 30;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9FD0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x10), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[14] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4B81)) as u64;
                n.r[31] = 0xFFFFFFFF801F7B94u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x4EF0)) as u64;
                n.cycles = cyc; n.pc = 0x801EF2BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7b94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7B94 => {
                cyc += 10;
                n.r[1] = 0x5u64;
                n.div(n.r[2] as i32, n.r[1] as i32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.hi;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x12)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x14), n.r[13] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[10] as u32).wrapping_add(0x18), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7BE0; return;
                } else {
                    cur_pc = 0x801F7BBC;
                }
            }
            0x801F7BBC => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0x4u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x14), 0u64 as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x18), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x801F7BE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7BE0 => {
                cyc += 24;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0x1400u64;
                n.r[12] = 0x24u64;
                n.w16(n.r[13] as u32, n.r[15] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0x10u64;
                n.r[9] = 0x11u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x6), n.r[10] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x8), n.r[9] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F7C3C;
            }
            0x801F7C3C => {
                cyc += 10;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x4EF0)) as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x16), n.r[10] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1A), n.r[9] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F79F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7C64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7c64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7C64 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF801F0000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x7FF4)) as i32 as i64 as u64;
                n.r[5] = 0x4u64;
                n.r[6] = 0x1Cu64;
                n.r[31] = 0xFFFFFFFF801F7C98u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802595E0; return;
            }
            0x801F7C98 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                cur_pc = 0x801F7C9C;
            }
            0x801F7C9C => {
                cyc += 18;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F7CF4;
                } else {
                    cur_pc = 0x801F7CE4;
                }
            }
            0x801F7CE4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[11] as u32) as u64;
                n.r[14] = n.r[10] | 0x1u64;
                n.w16(n.r[11] as u32, n.r[14] as u16);
                cur_pc = 0x801F7CF4;
            }
            0x801F7CF4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7D50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7D04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7d04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7D04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F7D0Cu64;
                n.r[4] = n.r[25];
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F7D0C => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[6] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7D24u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2340; return;
            }
            0x801F7D24 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFD800)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFF2C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7D50u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801F7D50 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7C9C; return;
                } else {
                    cur_pc = 0x801F7D64;
                }
            }
            0x801F7D64 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                cur_pc = 0x801F7D70;
            }
            0x801F7D70 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F79A4; return;
                } else {
                    cur_pc = 0x801F7D84;
                }
            }
            0x801F7D84 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF801F0000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x7FF4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7DA0u64;
                n.r[6] = 0x70u64;
                n.cycles = cyc; n.pc = 0x802595E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7da0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7DA0 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7E74; return;
                } else {
                    cur_pc = 0x801F7DB4;
                }
            }
            0x801F7DB4 => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x3u64;
                let b_taken = n.r[25] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5818), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x801F7E14;
                } else {
                    cur_pc = 0x801F7DF0;
                }
            }
            0x801F7DF0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[8] = ((n.r[24] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F7E08;
                } else {
                    cur_pc = 0x801F7E00;
                }
            }
            0x801F7E00 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801F7E08;
            }
            0x801F7E08 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5830), n.r[9] as u8);
                cur_pc = 0x801F7E14;
            }
            0x801F7E14 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0x1Eu64;
                n.w16((n.r[10] as u32).wrapping_add(0x16), n.r[12] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[25] = ((n.r[13] as i32) >> 2) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7E3C; return;
                } else {
                    cur_pc = 0x801F7E34;
                }
            }
            0x801F7E34 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F7E3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7e3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7E3C => {
                cyc += 14;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7DB4; return;
                } else {
                    cur_pc = 0x801F7E74;
                }
            }
            0x801F7E74 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x80u64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7F28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7EA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7ea0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7EA0 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0xC), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0x400u64;
                n.r[13] = 0xFFFFFFFFFFFFFFE0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x10), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0x28u64;
                n.r[24] = 0xDu64;
                n.w16(n.r[10] as u32, n.r[8] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[13] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x14), n.r[24] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1A), 0u64 as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x1A)) as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x16), n.r[8] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x801F7F20;
            }
            0x801F7F20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x10), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7F38; return;
                } else {
                    cur_pc = 0x801F7F28;
                }
            }
            0x801F7F28 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x10), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x801F7F38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7f38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7F38 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x18), n.r[9] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F7F58u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x57D8), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801F8228; return;
            }
            0x801F7F58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F7F60u64;
                n.cycles = cyc; n.pc = 0x801FDE50; return;
            }
            0x801F7F60 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F7F74 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x80u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x706C)) as u64;
                cur_pc = 0x801F7F98;
            }
            0x801F7F98 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F7FB0;
                } else {
                    cur_pc = 0x801F7FA8;
                }
            }
            0x801F7FA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = if n.r[4] < 0x1u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7FEC; return;
                } else {
                    cur_pc = 0x801F7FB0;
                }
            }
            0x801F7FB0 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4B00)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[12] = n.r[9] & n.r[11];
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7FE4; return;
                } else {
                    cur_pc = 0x801F7FDC;
                }
            }
            0x801F7FDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F7FE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F7FE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f7fe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F7FE4 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801F7FE8;
            }
            0x801F7FE8 => {
                cyc += 2;
                n.r[2] = n.r[5];
                cur_pc = 0x801F7FEC;
            }
            0x801F7FEC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F7FF4 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F801C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

