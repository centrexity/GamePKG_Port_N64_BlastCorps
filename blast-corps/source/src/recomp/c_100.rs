// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802AF104 {
            if v_pc < 0x802AE8B8 {
                if v_pc < 0x802AE47C {
                    if v_pc < 0x802AE220 {
                        if v_pc >= 0x802AE084 && v_pc <= 0x802AE084 { f_802ae084(n); }
                        else                         if v_pc >= 0x802AE104 && v_pc <= 0x802AE160 { f_802ae104(n); }
                        else                         if v_pc >= 0x802AE190 && v_pc <= 0x802AE218 { f_802ae190(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AE220 && v_pc <= 0x802AE2B0 { f_802ae220(n); }
                        else                         if v_pc >= 0x802AE2B8 && v_pc <= 0x802AE308 { f_802ae2b8(n); }
                        else                         if v_pc >= 0x802AE35C && v_pc <= 0x802AE3F0 { f_802ae35c(n); }
                        else                         if v_pc >= 0x802AE3FC && v_pc <= 0x802AE3FC { f_802ae3fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AE65C {
                        if v_pc >= 0x802AE47C && v_pc <= 0x802AE51C { f_802ae47c(n); }
                        else                         if v_pc >= 0x802AE530 && v_pc <= 0x802AE5A8 { f_802ae530(n); }
                        else                         if v_pc >= 0x802AE5BC && v_pc <= 0x802AE63C { f_802ae5bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AE65C && v_pc <= 0x802AE6E4 { f_802ae65c(n); }
                        else                         if v_pc >= 0x802AE6F8 && v_pc <= 0x802AE794 { f_802ae6f8(n); }
                        else                         if v_pc >= 0x802AE7A8 && v_pc <= 0x802AE800 { f_802ae7a8(n); }
                        else                         if v_pc >= 0x802AE81C && v_pc <= 0x802AE888 { f_802ae81c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802AED1C {
                    if v_pc < 0x802AEA90 {
                        if v_pc >= 0x802AE8B8 && v_pc <= 0x802AE954 { f_802ae8b8(n); }
                        else                         if v_pc >= 0x802AE95C && v_pc <= 0x802AE9F8 { f_802ae95c(n); }
                        else                         if v_pc >= 0x802AEA00 && v_pc <= 0x802AEA84 { f_802aea00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AEA90 && v_pc <= 0x802AEB10 { f_802aea90(n); }
                        else                         if v_pc >= 0x802AEB38 && v_pc <= 0x802AEBD8 { f_802aeb38(n); }
                        else                         if v_pc >= 0x802AEBE4 && v_pc <= 0x802AEC3C { f_802aebe4(n); }
                        else                         if v_pc >= 0x802AEC8C && v_pc <= 0x802AECF4 { f_802aec8c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AEEC8 {
                        if v_pc >= 0x802AED1C && v_pc <= 0x802AED68 { f_802aed1c(n); }
                        else                         if v_pc >= 0x802AEDC8 && v_pc <= 0x802AEE34 { f_802aedc8(n); }
                        else                         if v_pc >= 0x802AEE38 && v_pc <= 0x802AEEB8 { f_802aee38(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AEEC8 && v_pc <= 0x802AEF60 { f_802aeec8(n); }
                        else                         if v_pc >= 0x802AEF68 && v_pc <= 0x802AEFE8 { f_802aef68(n); }
                        else                         if v_pc >= 0x802AEFF4 && v_pc <= 0x802AF070 { f_802aeff4(n); }
                        else                         if v_pc >= 0x802AF098 && v_pc <= 0x802AF0F8 { f_802af098(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802AF88C {
                if v_pc < 0x802AF4BC {
                    if v_pc < 0x802AF270 {
                        if v_pc >= 0x802AF104 && v_pc <= 0x802AF1AC { f_802af104(n); }
                        else                         if v_pc >= 0x802AF1B0 && v_pc <= 0x802AF208 { f_802af1b0(n); }
                        else                         if v_pc >= 0x802AF214 && v_pc <= 0x802AF268 { f_802af214(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AF270 && v_pc <= 0x802AF270 { f_802af270(n); }
                        else                         if v_pc >= 0x802AF2EC && v_pc <= 0x802AF38C { f_802af2ec(n); }
                        else                         if v_pc >= 0x802AF394 && v_pc <= 0x802AF410 { f_802af394(n); }
                        else                         if v_pc >= 0x802AF424 && v_pc <= 0x802AF4A4 { f_802af424(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AF684 {
                        if v_pc >= 0x802AF4BC && v_pc <= 0x802AF544 { f_802af4bc(n); }
                        else                         if v_pc >= 0x802AF558 && v_pc <= 0x802AF5E4 { f_802af558(n); }
                        else                         if v_pc >= 0x802AF5F0 && v_pc <= 0x802AF67C { f_802af5f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AF684 && v_pc <= 0x802AF724 { f_802af684(n); }
                        else                         if v_pc >= 0x802AF72C && v_pc <= 0x802AF7AC { f_802af72c(n); }
                        else                         if v_pc >= 0x802AF7B4 && v_pc <= 0x802AF850 { f_802af7b4(n); }
                        else                         if v_pc >= 0x802AF85C && v_pc <= 0x802AF878 { f_802af85c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802AFC60 {
                    if v_pc < 0x802AFA10 {
                        if v_pc >= 0x802AF88C && v_pc <= 0x802AF928 { f_802af88c(n); }
                        else                         if v_pc >= 0x802AF938 && v_pc <= 0x802AF964 { f_802af938(n); }
                        else                         if v_pc >= 0x802AF974 && v_pc <= 0x802AFA0C { f_802af974(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AFA10 && v_pc <= 0x802AFA94 { f_802afa10(n); }
                        else                         if v_pc >= 0x802AFAA8 && v_pc <= 0x802AFB20 { f_802afaa8(n); }
                        else                         if v_pc >= 0x802AFB2C && v_pc <= 0x802AFB84 { f_802afb2c(n); }
                        else                         if v_pc >= 0x802AFBA0 && v_pc <= 0x802AFC44 { f_802afba0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AFE18 {
                        if v_pc >= 0x802AFC60 && v_pc <= 0x802AFCE0 { f_802afc60(n); }
                        else                         if v_pc >= 0x802AFCEC && v_pc <= 0x802AFCEC { f_802afcec(n); }
                        else                         if v_pc >= 0x802AFD6C && v_pc <= 0x802AFE04 { f_802afd6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AFE18 && v_pc <= 0x802AFE90 { f_802afe18(n); }
                        else                         if v_pc >= 0x802AFEA4 && v_pc <= 0x802AFF24 { f_802afea4(n); }
                        else                         if v_pc >= 0x802AFF44 && v_pc <= 0x802AFFA4 { f_802aff44(n); }
                        else                         if v_pc >= 0x802AFFD4 && v_pc <= 0x802AFFFC { f_802affd4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802AE084 || nxt > 0x802AFFFC { return; }
    }
}

pub fn f_802ae084(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE084 => {
                cyc += 33;
                n.r[19] = 0x3E360000u64;
                n.r[26] = 0x3E3E0000u64;
                n.r[1] = 0x3E450000u64;
                n.r[9] = 0x3E4D0000u64;
                n.r[17] = 0x3E550000u64;
                n.r[25] = 0x3E5D0000u64;
                n.r[1] = 0x3E650000u64;
                n.r[9] = 0x3E6D0000u64;
                n.r[17] = 0x3E760000u64;
                n.r[26] = 0x3E7E0000u64;
                n.r[3] = 0x3E870000u64;
                n.r[12] = 0x3E900000u64;
                n.r[21] = 0x3E990000u64;
                n.r[30] = 0x3EA30000u64;
                n.r[8] = 0x3EAD0000u64;
                n.r[18] = 0x3EB70000u64;
                n.r[28] = 0x3EC10000u64;
                n.r[7] = 0x3ECC0000u64;
                n.r[18] = 0x3ED70000u64;
                n.r[29] = 0x3EE30000u64;
                n.r[9] = 0x3EEF0000u64;
                n.r[21] = 0x3EFC0000u64;
                n.r[2] = 0x3F090000u64;
                n.r[16] = 0x3F170000u64;
                n.r[31] = 0x3F260000u64;
                n.r[14] = 0x3F360000u64;
                n.r[31] = 0x3F480000u64;
                n.r[17] = 0x3F5B0000u64;
                n.r[6] = 0x3F710000u64;
                n.r[30] = 0x3F8B0000u64;
                n.r[27] = 0x3FAD0000u64;
                n.r[5] = 0x3FFF0000u64;
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae104(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE104 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[3] = n.r[3] & 0xFFFu64;
                n.fpu_mtc1(12, n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5CA0));
                n.fpu_w(32, 12, 12);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.fpu_s(2, 12, 12, 4);
                n.r[31] = 0xFFFFFFFF802AE134u64;
                n.cycles = cyc; n.pc = 0x802AE1BC; return;
            }
            0x802AE134 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_add(0x5C9C));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(2, 0, 0, 12);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(36, 0, 0, 0);
                n.r[30] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE160 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[3] = n.r[3] & 0xFFFu64;
                n.fpu_mtc1(12, n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5CA0));
                n.fpu_w(32, 12, 12);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.fpu_s(2, 12, 12, 4);
                n.r[31] = 0xFFFFFFFF802AE190u64;
                n.cycles = cyc; n.pc = 0x802AE290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae190(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE190 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_add(0x5C9C));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(2, 0, 0, 12);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(36, 0, 0, 0);
                n.r[30] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE1BC => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C70));
                n.fpu_s(5, 12, 12, 0);
                cur_pc = 0x802AE1C8;
            }
            0x802AE1C8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_s(52, 0, 4, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802AE1E8;
                } else {
                    cur_pc = 0x802AE1D8;
                }
            }
            0x802AE1D8 => {
                cyc += 4;
                n.fpu_s(1, 12, 12, 4);
                n.fpu_s(52, 0, 4, 12);
                let b_taken = n.fpu_cond();
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE1D8; return; }
                    cur_pc = 0x802AE1D8;
                } else {
                    cur_pc = 0x802AE1E8;
                }
            }
            0x802AE1E8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5C74));
                n.fpu_s(52, 0, 6, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802AE200;
                } else {
                    cur_pc = 0x802AE1FC;
                }
            }
            0x802AE1FC => {
                cyc += 2;
                n.fpu_s(1, 12, 4, 12);
                cur_pc = 0x802AE200;
            }
            0x802AE200 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C78));
                n.r[4] = 0x0u64;
                n.fpu_s(52, 0, 4, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AE220; return;
                } else {
                    cur_pc = 0x802AE218;
                }
            }
            0x802AE218 => {
                cyc += 3;
                n.fpu_s(1, 12, 6, 12);
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802AE220; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE220 => {
                cyc += 25;
                n.fpu_s(2, 10, 12, 12);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_add(0x5C7C));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C84));
                n.fpu_s(2, 12, 10, 10);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5C8C));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5C94));
                n.fpu_s(2, 14, 12, 10);
                n.fpu_s(2, 16, 12, 12);
                n.fpu_s(2, 10, 10, 2);
                n.fpu_s(1, 0, 0, 10);
                n.fpu_s(2, 12, 12, 4);
                n.fpu_s(0, 0, 0, 12);
                n.fpu_s(2, 14, 14, 6);
                n.fpu_s(1, 0, 0, 14);
                n.fpu_s(2, 16, 16, 8);
                let b_taken = n.r[4] == 0u64;
                n.fpu_s(0, 0, 0, 16);
                if b_taken {
                    cur_pc = 0x802AE288;
                } else {
                    cur_pc = 0x802AE284;
                }
            }
            0x802AE284 => {
                cyc += 2;
                n.fpu_s(7, 0, 0, 0);
                cur_pc = 0x802AE288;
            }
            0x802AE288 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE290 => {
                cyc += 3;
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                cur_pc = 0x802AE298;
            }
            0x802AE298 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_s(52, 0, 12, 6);
                n.r[4] = 0x0u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C70));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AE2B8; return;
                } else {
                    cur_pc = 0x802AE2B0;
                }
            }
            0x802AE2B0 => {
                cyc += 3;
                n.fpu_s(5, 12, 12, 0);
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802AE2B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae2b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE2B8 => {
                cyc += 3;
                n.fpu_s(52, 0, 4, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802AE2D4;
                } else {
                    cur_pc = 0x802AE2C4;
                }
            }
            0x802AE2C4 => {
                cyc += 4;
                n.fpu_s(1, 12, 12, 4);
                n.fpu_s(52, 0, 4, 12);
                let b_taken = n.fpu_cond();
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE2C4; return; }
                    cur_pc = 0x802AE2C4;
                } else {
                    cur_pc = 0x802AE2D4;
                }
            }
            0x802AE2D4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5C74));
                n.fpu_s(52, 0, 6, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802AE2F0;
                } else {
                    cur_pc = 0x802AE2E8;
                }
            }
            0x802AE2E8 => {
                cyc += 3;
                n.fpu_s(1, 12, 4, 12);
                n.r[4] = n.r[4] ^ 0x1u64;
                cur_pc = 0x802AE2F0;
            }
            0x802AE2F0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C78));
                n.fpu_s(52, 0, 4, 12);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802AE308;
                } else {
                    cur_pc = 0x802AE304;
                }
            }
            0x802AE304 => {
                cyc += 2;
                n.fpu_s(1, 12, 6, 12);
                cur_pc = 0x802AE308;
            }
            0x802AE308 => {
                cyc += 21;
                n.fpu_s(2, 10, 12, 12);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_add(0x5C80));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5C88));
                n.fpu_s(2, 14, 10, 10);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5C90));
                n.fpu_s(2, 16, 14, 10);
                n.fpu_s(2, 10, 10, 2);
                n.fpu_s(1, 0, 0, 10);
                n.fpu_s(2, 14, 14, 4);
                n.fpu_s(0, 0, 0, 14);
                n.fpu_s(2, 16, 16, 6);
                n.fpu_s(1, 0, 0, 16);
                n.fpu_s(2, 0, 0, 12);
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AE360; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AE35C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae35c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE35C => {
                cyc += 2;
                n.fpu_s(7, 0, 0, 0);
                cur_pc = 0x802AE360;
            }
            0x802AE360 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE370 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xC80)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xC80)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE3F0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802AE3F0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802AE3FCu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFD760)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae3fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE3FC => {
                cyc += 33;
                n.r[9] = 0x1Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFE2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x1Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFE2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x23u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFDDu64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x23u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFDDu64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.cycles = cyc; n.pc = 0x802AE47C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae47c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE47C => {
                cyc += 20;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0x1u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD825)) as i32 as i64 as u64;
                n.w8(n.r[18] as u32, n.r[17] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27D9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DC), 0u64 as u8);
                n.r[17] = 0x0u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[17] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE4CCu64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802AE4CC => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802AE508u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802AE508 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE51Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AE51C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE530u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae530(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE530 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE544u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AE544 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE55Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802AE55C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE570u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AE570 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802AE584u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802AE584 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE594u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802AE594 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AE5A8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AE5A8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802AE5BCu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae5bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE5BC => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFFD8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x28u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x28u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x64u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                cur_pc = 0x802AE63C;
            }
            0x802AE63C => {
                cyc += 8;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE65Cu64;
                n.r[11] = 0x4E20u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae65c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE65C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x28u64;
                n.r[6] = 0xFu64;
                n.r[31] = 0xFFFFFFFF802AE674u64;
                n.r[7] = 0xFu64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802AE674 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE684u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802AEEC8; return;
            }
            0x802AE684 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE6BCu64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802AE6BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AE6D0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AE6D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AE6E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AE6E4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AE6F8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae6f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE6F8 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AE714u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802AE714 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AE728u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AE728 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AE73Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AE73C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AE750u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AE750 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AE76Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802AE76C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AE780u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AE780 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AE794u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AE794 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AE7A8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae7a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE7A8 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AE7C4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802AE7C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AE7D8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AE7D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AE7ECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AE7EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AE800u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AE800 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AE81Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae81c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE81C => {
                cyc += 17;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE860 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AE878u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802AE878 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AE888 => {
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
                n.cycles = cyc; n.pc = 0x802AE8B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae8b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE8B8 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7812), n.r[5] as u8);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD825)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[5] as u32) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEB38; return;
                } else {
                    cur_pc = 0x802AE8F4;
                }
            }
            0x802AE8F4 => {
                cyc += 9;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x5CB1)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4456)) as u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x1u64;
                cur_pc = 0x802AE914;
            }
            0x802AE914 => {
                cyc += 4;
                n.r[7] = n.r8(n.r[6] as u32) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[7] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AE95C; return;
                } else {
                    cur_pc = 0x802AE924;
                }
            }
            0x802AE924 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[8];
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE914; return; }
                    cur_pc = 0x802AE914;
                } else {
                    cur_pc = 0x802AE92C;
                }
            }
            0x802AE92C => {
                cyc += 3;
                n.r[7] = n.r8((n.r[6] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[7] != n.r[9];
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE914; return; }
                    cur_pc = 0x802AE914;
                } else {
                    cur_pc = 0x802AE938;
                }
            }
            0x802AE938 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[6] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802AE954;
                } else {
                    cur_pc = 0x802AE944;
                }
            }
            0x802AE944 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AE94Cu64;
                n.cycles = cyc; n.pc = 0x802AEB9C; return;
            }
            0x802AE94C => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE914; return; }
                    cur_pc = 0x802AE914;
                } else {
                    cur_pc = 0x802AE954;
                }
            }
            0x802AE954 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[6] as u32).wrapping_add(0x2)) as u64;
                n.r[11] = n.r8((n.r[6] as u32).wrapping_add(0x3)) as u64;
                n.cycles = cyc; n.pc = 0x802AE95C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ae95c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AE95C => {
                cyc += 15;
                n.multu(n.r[4] as u32, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27D8), n.r[10] as u8);
                n.r[6] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27D9), n.r[6] as u8);
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.lo;
                n.w32((n.r[1] as u32).wrapping_sub(0x27E4), n.r[6] as u32);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFD760)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                cur_pc = 0x802AE994;
            }
            0x802AE994 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[6] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802AE9B8;
                } else {
                    cur_pc = 0x802AE9A0;
                }
            }
            0x802AE9A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AE9A8u64;
                n.cycles = cyc; n.pc = 0x802AEC3C; return;
            }
            0x802AE9A8 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEB38; return;
                } else {
                    cur_pc = 0x802AE9B0;
                }
            }
            0x802AE9B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AE994; return; }
                    cur_pc = 0x802AE994;
                } else {
                    cur_pc = 0x802AE9B8;
                }
            }
            0x802AE9B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AE9C0u64;
                n.r[6] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AEC3C; return;
            }
            0x802AE9C0 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEB38; return;
                } else {
                    cur_pc = 0x802AE9C8;
                }
            }
            0x802AE9C8 => {
                cyc += 10;
                n.r[8] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[8] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[8] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[8] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x27D8)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEA08; return;
                } else {
                    cur_pc = 0x802AE9F0;
                }
            }
            0x802AE9F0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEA10; return;
                } else {
                    cur_pc = 0x802AE9F8;
                }
            }
            0x802AE9F8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEA18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AEA00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aea00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEA00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0xC00u64;
                if b_taken {
                    cur_pc = 0x802AEA1C;
                } else {
                    cur_pc = 0x802AEA08;
                }
            }
            0x802AEA08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802AEA1C;
                } else {
                    cur_pc = 0x802AEA10;
                }
            }
            0x802AEA10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x800u64;
                if b_taken {
                    cur_pc = 0x802AEA1C;
                } else {
                    cur_pc = 0x802AEA18;
                }
            }
            0x802AEA18 => {
                cyc += 2;
                n.r[8] = 0x400u64;
                cur_pc = 0x802AEA1C;
            }
            0x802AEA1C => {
                cyc += 7;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[8] as u16);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x27D8)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802AEA4C;
                } else {
                    cur_pc = 0x802AEA38;
                }
            }
            0x802AEA38 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AEA4C;
                } else {
                    cur_pc = 0x802AEA40;
                }
            }
            0x802AEA40 => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802AEA54;
                } else {
                    cur_pc = 0x802AEA4C;
                }
            }
            0x802AEA4C => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                cur_pc = 0x802AEA54;
            }
            0x802AEA54 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27EC), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4456)) as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xBu64;
                let b_taken = n.r[9] == n.r[1];
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEA98; return;
                } else {
                    cur_pc = 0x802AEA84;
                }
            }
            0x802AEA84 => {
                cyc += 3;
                n.r[1] = 0x11u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEA98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AEA90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aea90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEA90 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802AEA9C;
                } else {
                    cur_pc = 0x802AEA98;
                }
            }
            0x802AEA98 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1F4)) as i32 as i64 as u64;
                cur_pc = 0x802AEA9C;
            }
            0x802AEA9C => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F4), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[8] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DA), n.r[8] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AEAD4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AEAD4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AEAE8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AEAE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AEAFCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AEAFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AEB10u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AEB10 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEB3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AEB38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aeb38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEB38 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802AEB3C;
            }
            0x802AEB3C => {
                cyc += 24;
                n.fpu_ldc1(20, n.r[29] as u32);
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27D9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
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
                n.w8((n.r[1] as u32).wrapping_add(0x7812), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AEB9C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[7] != n.r[1];
                n.r[5] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802AEBD8;
                } else {
                    cur_pc = 0x802AEBB0;
                }
            }
            0x802AEBB0 => {
                cyc += 6;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (3277i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[7] as i64) < (3509i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEC2C; return;
                } else {
                    cur_pc = 0x802AEBC8;
                }
            }
            0x802AEBC8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEC2C; return;
                } else {
                    cur_pc = 0x802AEBD0;
                }
            }
            0x802AEBD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEC2C; return;
                } else {
                    cur_pc = 0x802AEBD8;
                }
            }
            0x802AEBD8 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[7] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEC2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AEBE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aebe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEBE4 => {
                cyc += 6;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (2100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[7] as i64) < (2401i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AEC2C;
                } else {
                    cur_pc = 0x802AEBFC;
                }
            }
            0x802AEBFC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AEC2C;
                } else {
                    cur_pc = 0x802AEC04;
                }
            }
            0x802AEC04 => {
                cyc += 6;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (1200i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[7] as i64) < (1501i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AEC2C;
                } else {
                    cur_pc = 0x802AEC1C;
                }
            }
            0x802AEC1C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AEC2C;
                } else {
                    cur_pc = 0x802AEC24;
                }
            }
            0x802AEC24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802AEC2C;
                } else {
                    cur_pc = 0x802AEC2C;
                }
            }
            0x802AEC2C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AEC3C => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r8((n.r[20] as u32).wrapping_sub(0x27D8)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[28]);
                let b_taken = n.r[20] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AECF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AEC90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aec8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEC8C => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                cur_pc = 0x802AEC90;
            }
            0x802AEC90 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[20] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AED1C; return;
                } else {
                    cur_pc = 0x802AEC9C;
                }
            }
            0x802AEC9C => {
                cyc += 2;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AECCC;
                } else {
                    cur_pc = 0x802AECA4;
                }
            }
            0x802AECA4 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AED40; return;
                } else {
                    cur_pc = 0x802AECCC;
                }
            }
            0x802AECCC => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AED40; return;
                } else {
                    cur_pc = 0x802AECF4;
                }
            }
            0x802AECF4 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AED40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AED1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aed1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AED1C => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F8), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27F0), n.r[16] as u32);
                cur_pc = 0x802AED40;
            }
            0x802AED40 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x27E4)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AED60u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802AED60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AED68u64;
                n.cycles = cyc; n.pc = 0x802AFA64; return;
            }
            0x802AED68 => {
                cyc += 24;
                n.r[2] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32) >> 1) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x27E4), n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5CB0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = 0x0u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AEDC8u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aedc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEDC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEDD0u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802AEDD0 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802AEDECu64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802AEDEC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0xBu64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AEE1C;
                } else {
                    cur_pc = 0x802AEE00;
                }
            }
            0x802AEE00 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x27F4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AEE1Cu64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F994; return;
            }
            0x802AEE1C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802AEE34;
                } else {
                    cur_pc = 0x802AEE2C;
                }
            }
            0x802AEE2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AEE38; return;
                } else {
                    cur_pc = 0x802AEE34;
                }
            }
            0x802AEE34 => {
                cyc += 2;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802AEE38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aee38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEE38 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AEE84 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AEEB8u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802AEEB8 => {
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

pub fn f_802aeec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEEC8 => {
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
                cur_pc = 0x802AEEF8;
            }
            0x802AEEF8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AEF24u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFD760)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AEE84; return;
            }
            0x802AEF24 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802AEF58;
                } else {
                    cur_pc = 0x802AEF30;
                }
            }
            0x802AEF30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEF38u64;
                n.cycles = cyc; n.pc = 0x802AF4BC; return;
            }
            0x802AEF38 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x27DA)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802AEF58;
                } else {
                    cur_pc = 0x802AEF48;
                }
            }
            0x802AEF48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEF50u64;
                n.cycles = cyc; n.pc = 0x802AF340; return;
            }
            0x802AEF50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF070; return;
                } else {
                    cur_pc = 0x802AEF58;
                }
            }
            0x802AEF58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEF60u64;
                n.cycles = cyc; n.pc = 0x802AFBA0; return;
            }
            0x802AEF60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEF68u64;
                n.cycles = cyc; n.pc = 0x802AFB84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aef68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEF68 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r64((n.r[15] as u32).wrapping_add(0x4A98));
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802AEF80;
                } else {
                    cur_pc = 0x802AEF78;
                }
            }
            0x802AEF78 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r64((n.r[15] as u32).wrapping_add(0x4A90));
                cur_pc = 0x802AEF80;
            }
            0x802AEF80 => {
                cyc += 3;
                n.r[1] = 0x800u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF070; return;
                } else {
                    cur_pc = 0x802AEF8C;
                }
            }
            0x802AEF8C => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF070; return;
                } else {
                    cur_pc = 0x802AEF94;
                }
            }
            0x802AEF94 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF070; return;
                } else {
                    cur_pc = 0x802AEF9C;
                }
            }
            0x802AEF9C => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802AEFB8u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7834; return;
            }
            0x802AEFB8 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802AEFD0;
                } else {
                    cur_pc = 0x802AEFC8;
                }
            }
            0x802AEFC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AEFD0u64;
                n.cycles = cyc; n.pc = 0x802A77D0; return;
            }
            0x802AEFD0 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2328u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AEFE8u64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802AEFE8 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AEFF4u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aeff4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AEFF4 => {
                cyc += 5;
                n.r[1] = 0x42700000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AF008u64;
                n.r[15] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802AF008 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x27DC)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802AF024;
                } else {
                    cur_pc = 0x802AF018;
                }
            }
            0x802AF018 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802AF024u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD822)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802AF024 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF03Cu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802AF03C => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[25] = 0x3Cu64;
                n.r[30] = 0x3Cu64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802AF070u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802AF070 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF0B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF098; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF098 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802AF0ACu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802AF0AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AF0C8;
                } else {
                    cur_pc = 0x802AF0B4;
                }
            }
            0x802AF0B4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802AF0C8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802AF0C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF0D0u64;
                n.cycles = cyc; n.pc = 0x802AFA64; return;
            }
            0x802AF0D0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x27DA)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF270; return;
                } else {
                    cur_pc = 0x802AF0E0;
                }
            }
            0x802AF0E0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r64((n.r[2] as u32).wrapping_add(0x4A98));
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802AF0F8;
                } else {
                    cur_pc = 0x802AF0F0;
                }
            }
            0x802AF0F0 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r64((n.r[2] as u32).wrapping_add(0x4A90));
                cur_pc = 0x802AF0F8;
            }
            0x802AF0F8 => {
                cyc += 3;
                n.r[2] = n.r[2] & 0x1801u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF268; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF104; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af104(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF104 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5CB0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF148u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802AF148 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF150u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802AF150 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF158u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802AF158 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802AF174u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802AF174 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF268; return;
                } else {
                    cur_pc = 0x802AF184;
                }
            }
            0x802AF184 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF18Cu64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802AF18C => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802AF19Cu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DC), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802AF19C => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF1B0; return;
                } else {
                    cur_pc = 0x802AF1AC;
                }
            }
            0x802AF1AC => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AF1B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af1b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF1B0 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802AF1C0;
                } else {
                    cur_pc = 0x802AF1BC;
                }
            }
            0x802AF1BC => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AF1C0;
            }
            0x802AF1C0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802AF1D4;
                } else {
                    cur_pc = 0x802AF1CC;
                }
            }
            0x802AF1CC => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AF1D4;
            }
            0x802AF1D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF228; return;
                } else {
                    cur_pc = 0x802AF1DC;
                }
            }
            0x802AF1DC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF228; return;
                } else {
                    cur_pc = 0x802AF1E8;
                }
            }
            0x802AF1E8 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DC), 0u64 as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (30i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AF208;
                } else {
                    cur_pc = 0x802AF1F8;
                }
            }
            0x802AF1F8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF218; return;
                } else {
                    cur_pc = 0x802AF200;
                }
            }
            0x802AF200 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1Eu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF218; return;
                } else {
                    cur_pc = 0x802AF208;
                }
            }
            0x802AF208 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-29i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF218; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF214; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af214(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF214 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFE2u64;
                cur_pc = 0x802AF218;
            }
            0x802AF218 => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF270; return;
                } else {
                    cur_pc = 0x802AF228;
                }
            }
            0x802AF228 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF230u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802AF230 => {
                cyc += 5;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[31] = 0xFFFFFFFF802AF244u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802AF244 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27DE), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802AF258u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802AF258 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AF260u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802AF260 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF270; return;
                } else {
                    cur_pc = 0x802AF268;
                }
            }
            0x802AF268 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DC), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802AF270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af270(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF270 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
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
                n.r[31] = 0xFFFFFFFF802AF2ECu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af2ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF2EC => {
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
            0x802AF340 => {
                cyc += 5;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[9] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r8((n.r[18] as u32).wrapping_sub(0x27D8)) as u64;
                cur_pc = 0x802AF350;
            }
            0x802AF350 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.r[16] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF3A4; return;
                } else {
                    cur_pc = 0x802AF378;
                }
            }
            0x802AF378 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[18] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF39C; return;
                } else {
                    cur_pc = 0x802AF384;
                }
            }
            0x802AF384 => {
                cyc += 2;
                let b_taken = n.r[18] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF394; return;
                } else {
                    cur_pc = 0x802AF38C;
                }
            }
            0x802AF38C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFF9C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF3A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF394; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF394 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802AF3A8;
                } else {
                    cur_pc = 0x802AF39C;
                }
            }
            0x802AF39C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFF9C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802AF3A8;
                } else {
                    cur_pc = 0x802AF3A4;
                }
            }
            0x802AF3A4 => {
                cyc += 2;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                cur_pc = 0x802AF3A8;
            }
            0x802AF3A8 => {
                cyc += 9;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w32(n.r[9] as u32, n.r[16] as u32);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF3CCu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802AF3CC => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x27D8)) as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x27EC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF448; return;
                } else {
                    cur_pc = 0x802AF3E4;
                }
            }
            0x802AF3E4 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF42C; return;
                } else {
                    cur_pc = 0x802AF3EC;
                }
            }
            0x802AF3EC => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AF410;
                } else {
                    cur_pc = 0x802AF3F4;
                }
            }
            0x802AF3F4 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF464; return;
                } else {
                    cur_pc = 0x802AF408;
                }
            }
            0x802AF408 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF458; return;
                } else {
                    cur_pc = 0x802AF410;
                }
            }
            0x802AF410 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF464; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF424; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af424(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF424 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AF458;
                } else {
                    cur_pc = 0x802AF42C;
                }
            }
            0x802AF42C => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802AF464;
                } else {
                    cur_pc = 0x802AF440;
                }
            }
            0x802AF440 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AF458;
                } else {
                    cur_pc = 0x802AF448;
                }
            }
            0x802AF448 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802AF464;
                } else {
                    cur_pc = 0x802AF45C;
                }
            }
            0x802AF458 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802AF45C;
            }
            0x802AF45C => {
                cyc += 3;
                n.w8((n.r[1] as u32).wrapping_sub(0x27DA), 0u64 as u8);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                cur_pc = 0x802AF464;
            }
            0x802AF464 => {
                cyc += 16;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x27F4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD3A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0x0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32) >> 1) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF4A4u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802582C4; return;
            }
            0x802AF4A4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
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

pub fn f_802af4bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF4BC => {
                cyc += 2;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802AF4C0;
            }
            0x802AF4C0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[21] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF6BC; return;
                } else {
                    cur_pc = 0x802AF4D0;
                }
            }
            0x802AF4D0 => {
                cyc += 3;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF56C; return;
                } else {
                    cur_pc = 0x802AF4DC;
                }
            }
            0x802AF4DC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF4ECu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802AF4EC => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF508u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF508 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AF51Cu64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802AF51C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF530u64;
                n.r[3] = 0x46u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AF530 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF544u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AF544 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF558u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af558(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF558 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF56Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AF56C => {
                cyc += 6;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF584u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF584 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF590;
                }
            }
            0x802AF590 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF5A0u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF5A0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF5AC;
                }
            }
            0x802AF5AC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF5BCu64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF5BC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF5C8;
                }
            }
            0x802AF5C8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF5D8u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF5D8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF5E4;
                }
            }
            0x802AF5E4 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF5F0u64;
                n.r[5] = 0x14u64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af5f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF5F0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF5F8;
                }
            }
            0x802AF5F8 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF604u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802AF604 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF684; return;
                } else {
                    cur_pc = 0x802AF60C;
                }
            }
            0x802AF60C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AF64C;
                } else {
                    cur_pc = 0x802AF614;
                }
            }
            0x802AF614 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF630u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF630 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AF644u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AF644 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF64C;
                }
            }
            0x802AF64C => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF668u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF668 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AF67Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AF67C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF684; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af684(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF684 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF6A0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF6A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AF6B4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AF6B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA50; return;
                } else {
                    cur_pc = 0x802AF6BC;
                }
            }
            0x802AF6BC => {
                cyc += 4;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF834; return;
                } else {
                    cur_pc = 0x802AF6CC;
                }
            }
            0x802AF6CC => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AF6E8u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF6E8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF6F8u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF6F8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF72C; return;
                } else {
                    cur_pc = 0x802AF700;
                }
            }
            0x802AF700 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802AF714u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802AF714 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF724u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802AF724 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF7E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF72C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af72c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF72C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF73Cu64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF73C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802AF770;
                } else {
                    cur_pc = 0x802AF744;
                }
            }
            0x802AF744 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AF758u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802AF758 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF768u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802AF768 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF7E4; return;
                } else {
                    cur_pc = 0x802AF770;
                }
            }
            0x802AF770 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF780u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF780 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF7B4; return;
                } else {
                    cur_pc = 0x802AF788;
                }
            }
            0x802AF788 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802AF79Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802AF79C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF7ACu64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802AF7AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF7E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF7B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af7b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF7B4 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AF7D0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802AF7D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802AF7E4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802AF7E4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF7F8u64;
                n.r[3] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AF7F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF80Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AF80C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF820u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AF820 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802AF834u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AF834 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF844u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802AF844 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA48; return;
                } else {
                    cur_pc = 0x802AF850;
                }
            }
            0x802AF850 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF878; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AF85C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af85c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF85C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AF870u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802AF870 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF88C; return;
                } else {
                    cur_pc = 0x802AF878;
                }
            }
            0x802AF878 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AF88Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af88c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF88C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7424)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.r[1] = 0x31u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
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
                cur_pc = 0x802AF90C;
            }
            0x802AF90C => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                let b_taken = n.r[5] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF974; return;
                } else {
                    cur_pc = 0x802AF91C;
                }
            }
            0x802AF91C => {
                cyc += 3;
                n.r[1] = 0x26u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF974; return;
                } else {
                    cur_pc = 0x802AF928;
                }
            }
            0x802AF928 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF938u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af938(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF938 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x27E0)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x27E0), n.r[9] as u16);
                let b_taken = n.r[9] == n.r[5];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF974; return;
                } else {
                    cur_pc = 0x802AF950;
                }
            }
            0x802AF950 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[5] = 0x14u64;
                if b_taken {
                    cur_pc = 0x802AF964;
                } else {
                    cur_pc = 0x802AF958;
                }
            }
            0x802AF958 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[5] = 0x15u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AF974; return;
                } else {
                    cur_pc = 0x802AF964;
                }
            }
            0x802AF964 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AF974u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802af974(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AF974 => {
                cyc += 33;
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[8] = 0xBu64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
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
                n.r[4] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802AF9F4;
            }
            0x802AF9F4 => {
                cyc += 6;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                n.r[2] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFA10; return;
                } else {
                    cur_pc = 0x802AFA0C;
                }
            }
            0x802AFA0C => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AFA10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afa10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFA10 => {
                cyc += 6;
                n.divu(n.r[21] as u32, n.r[8] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                n.r[3] = n.r[21];
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802AFA2C;
                } else {
                    cur_pc = 0x802AFA28;
                }
            }
            0x802AFA28 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802AFA28); return;
            }
            0x802AFA2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AFA34u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AFA34 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD460)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AFA48u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AFA48 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                cur_pc = 0x802AFA50;
            }
            0x802AFA50 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AFA64 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFAA8; return;
                } else {
                    cur_pc = 0x802AFA94;
                }
            }
            0x802AFA94 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFAB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AFAA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afaa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFAA8 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AFAB8;
            }
            0x802AFAB8 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802AFAFCu64;
                n.r[23] = 0x4E20u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802AFAFC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802AFB20;
                } else {
                    cur_pc = 0x802AFB10;
                }
            }
            0x802AFB10 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD82C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AFB2C; return;
                } else {
                    cur_pc = 0x802AFB20;
                }
            }
            0x802AFB20 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AFB2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afb2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFB2C => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD818)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD80C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFB74u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802AFB74 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AFB84 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[19] = 0x8Cu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afba0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFBA0 => {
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
                n.r[3] = 0x28u64;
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
            0x802AFBFC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD760)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFC18u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802AFC18 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AFC28 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD760)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFC44u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFD808)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802AFC44 => {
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

pub fn f_802afc60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFC60 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AFCE0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802AFCE0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802AFCECu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afcec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFCEC => {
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802AFD6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afd6c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFD6C => {
                cyc += 18;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDC05)) as i32 as i64 as u64;
                n.r[10] = 0x32u64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2400), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FC), 0u64 as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFDB4u64;
                n.r[24] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802AFDB4 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802AFDF0u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802AFDF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE04u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AFE04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE18u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afe18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFE18 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE2Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802AFE2C => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE44u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802AFE44 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE58u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AFE58 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802AFE6Cu64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802AFE6C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFE7Cu64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802AFE7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AFE90u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802AFE90 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802AFEA4u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802afea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFEA4 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x64u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x64u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x3u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xDCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                cur_pc = 0x802AFF24;
            }
            0x802AFF24 => {
                cyc += 8;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFF44u64;
                n.r[11] = 0x1B58u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aff44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFF44 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x3Cu64;
                n.r[31] = 0xFFFFFFFF802AFF5Cu64;
                n.r[7] = 0x3Cu64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802AFF5C => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFF6Cu64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B03F4; return;
            }
            0x802AFF6C => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AFFA4u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802AFFA4 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6D), n.r[8] as u8);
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

pub fn f_802affd4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AFFD4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802AFFFCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802AFFFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0010u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

