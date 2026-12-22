// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802D6FE4 {
            if v_pc < 0x802D67D4 {
                if v_pc < 0x802D63AC {
                    if v_pc < 0x802D6178 {
                        if v_pc >= 0x802D6028 && v_pc <= 0x802D6028 { f_802d6028(n); }
                        else                         if v_pc >= 0x802D6068 && v_pc <= 0x802D6068 { f_802d6068(n); }
                        else                         if v_pc >= 0x802D60EC && v_pc <= 0x802D616C { f_802d60ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D6178 && v_pc <= 0x802D6178 { f_802d6178(n); }
                        else                         if v_pc >= 0x802D61F8 && v_pc <= 0x802D61F8 { f_802d61f8(n); }
                        else                         if v_pc >= 0x802D6278 && v_pc <= 0x802D6310 { f_802d6278(n); }
                        else                         if v_pc >= 0x802D6320 && v_pc <= 0x802D63A0 { f_802d6320(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D65B4 {
                        if v_pc >= 0x802D63AC && v_pc <= 0x802D6404 { f_802d63ac(n); }
                        else                         if v_pc >= 0x802D6420 && v_pc <= 0x802D64C8 { f_802d6420(n); }
                        else                         if v_pc >= 0x802D64D4 && v_pc <= 0x802D659C { f_802d64d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D65B4 && v_pc <= 0x802D6624 { f_802d65b4(n); }
                        else                         if v_pc >= 0x802D6634 && v_pc <= 0x802D668C { f_802d6634(n); }
                        else                         if v_pc >= 0x802D669C && v_pc <= 0x802D6740 { f_802d669c(n); }
                        else                         if v_pc >= 0x802D6748 && v_pc <= 0x802D67C8 { f_802d6748(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D6C4C {
                    if v_pc < 0x802D6994 {
                        if v_pc >= 0x802D67D4 && v_pc <= 0x802D6870 { f_802d67d4(n); }
                        else                         if v_pc >= 0x802D6884 && v_pc <= 0x802D6934 { f_802d6884(n); }
                        else                         if v_pc >= 0x802D693C && v_pc <= 0x802D6984 { f_802d693c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D6994 && v_pc <= 0x802D6A34 { f_802d6994(n); }
                        else                         if v_pc >= 0x802D6A40 && v_pc <= 0x802D6ACC { f_802d6a40(n); }
                        else                         if v_pc >= 0x802D6AF0 && v_pc <= 0x802D6BA4 { f_802d6af0(n); }
                        else                         if v_pc >= 0x802D6BB4 && v_pc <= 0x802D6C3C { f_802d6bb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D6DCC {
                        if v_pc >= 0x802D6C4C && v_pc <= 0x802D6CD4 { f_802d6c4c(n); }
                        else                         if v_pc >= 0x802D6CE4 && v_pc <= 0x802D6D50 { f_802d6ce4(n); }
                        else                         if v_pc >= 0x802D6D58 && v_pc <= 0x802D6DB0 { f_802d6d58(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D6DCC && v_pc <= 0x802D6E28 { f_802d6dcc(n); }
                        else                         if v_pc >= 0x802D6E3C && v_pc <= 0x802D6ED0 { f_802d6e3c(n); }
                        else                         if v_pc >= 0x802D6ED8 && v_pc <= 0x802D6F3C { f_802d6ed8(n); }
                        else                         if v_pc >= 0x802D6F48 && v_pc <= 0x802D6FC0 { f_802d6f48(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802D77C0 {
                if v_pc < 0x802D73E0 {
                    if v_pc < 0x802D71B4 {
                        if v_pc >= 0x802D6FE4 && v_pc <= 0x802D705C { f_802d6fe4(n); }
                        else                         if v_pc >= 0x802D706C && v_pc <= 0x802D7100 { f_802d706c(n); }
                        else                         if v_pc >= 0x802D7108 && v_pc <= 0x802D71AC { f_802d7108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D71B4 && v_pc <= 0x802D7220 { f_802d71b4(n); }
                        else                         if v_pc >= 0x802D7254 && v_pc <= 0x802D72B4 { f_802d7254(n); }
                        else                         if v_pc >= 0x802D72C0 && v_pc <= 0x802D7344 { f_802d72c0(n); }
                        else                         if v_pc >= 0x802D7350 && v_pc <= 0x802D73D4 { f_802d7350(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D75A4 {
                        if v_pc >= 0x802D73E0 && v_pc <= 0x802D7464 { f_802d73e0(n); }
                        else                         if v_pc >= 0x802D7470 && v_pc <= 0x802D7500 { f_802d7470(n); }
                        else                         if v_pc >= 0x802D750C && v_pc <= 0x802D7594 { f_802d750c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D75A4 && v_pc <= 0x802D7620 { f_802d75a4(n); }
                        else                         if v_pc >= 0x802D762C && v_pc <= 0x802D7660 { f_802d762c(n); }
                        else                         if v_pc >= 0x802D76C0 && v_pc <= 0x802D76F0 { f_802d76c0(n); }
                        else                         if v_pc >= 0x802D7720 && v_pc <= 0x802D7790 { f_802d7720(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D7BDC {
                    if v_pc < 0x802D7990 {
                        if v_pc >= 0x802D77C0 && v_pc <= 0x802D7830 { f_802d77c0(n); }
                        else                         if v_pc >= 0x802D7848 && v_pc <= 0x802D78A4 { f_802d7848(n); }
                        else                         if v_pc >= 0x802D78EC && v_pc <= 0x802D7980 { f_802d78ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D7990 && v_pc <= 0x802D7A0C { f_802d7990(n); }
                        else                         if v_pc >= 0x802D7A28 && v_pc <= 0x802D7AA0 { f_802d7a28(n); }
                        else                         if v_pc >= 0x802D7AA8 && v_pc <= 0x802D7B0C { f_802d7aa8(n); }
                        else                         if v_pc >= 0x802D7B40 && v_pc <= 0x802D7BD0 { f_802d7b40(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D7DD0 {
                        if v_pc >= 0x802D7BDC && v_pc <= 0x802D7C34 { f_802d7bdc(n); }
                        else                         if v_pc >= 0x802D7C4C && v_pc <= 0x802D7CE8 { f_802d7c4c(n); }
                        else                         if v_pc >= 0x802D7CEC && v_pc <= 0x802D7D30 { f_802d7cec(n); }
                        else                         if v_pc >= 0x802D7D60 && v_pc <= 0x802D7DAC { f_802d7d60(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D7DD0 && v_pc <= 0x802D7E2C { f_802d7dd0(n); }
                        else                         if v_pc >= 0x802D7E50 && v_pc <= 0x802D7ED4 { f_802d7e50(n); }
                        else                         if v_pc >= 0x802D7F00 && v_pc <= 0x802D7F64 { f_802d7f00(n); }
                        else                         if v_pc >= 0x802D7F98 && v_pc <= 0x802D7FF4 { f_802d7f98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802D6028 || nxt > 0x802D7FF4 { return; }
    }
}

pub fn f_802d6028(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6028 => {
                cyc += 16;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(1, 0, 4, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(1, 22, 8, 10);
                n.fpu_s(2, 8, 0, 0);
                n.fpu_s(6, 20, 0, 0);
                n.fpu_s(1, 24, 4, 6);
                n.fpu_s(2, 10, 22, 22);
                n.fpu_s(0, 4, 8, 10);
                n.fpu_s(2, 6, 24, 24);
                n.r[31] = 0xFFFFFFFF802D6068u64;
                n.fpu_s(0, 12, 4, 6);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6068(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6068 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFFBFF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 10, 0, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_d(3, 4, 8, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_d(32, 2, 4, 0);
                n.fpu_s(2, 20, 20, 2);
                n.fpu_s(2, 22, 22, 2);
                n.fpu_s(2, 24, 24, 2);
                n.fpu_s(2, 8, 6, 24);
                n.fpu_s(2, 4, 10, 22);
                n.fpu_s(1, 26, 8, 4);
                n.fpu_s(2, 8, 10, 20);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(2, 10, 4, 24);
                n.fpu_s(1, 28, 8, 10);
                n.fpu_s(2, 8, 4, 22);
                n.fpu_s(2, 10, 6, 20);
                n.fpu_s(1, 30, 8, 10);
                n.fpu_s(2, 4, 26, 26);
                n.fpu_s(2, 6, 28, 28);
                n.fpu_s(0, 8, 4, 6);
                n.fpu_s(2, 10, 30, 30);
                n.r[31] = 0xFFFFFFFF802D60ECu64;
                n.fpu_s(0, 12, 8, 10);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d60ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D60EC => {
                cyc += 33;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 6, 0, 0);
                n.fpu_d(3, 8, 4, 6);
                n.fpu_d(32, 2, 8, 0);
                n.fpu_s(2, 26, 26, 2);
                n.fpu_s(2, 28, 28, 2);
                n.fpu_s(2, 30, 30, 2);
                n.fpu_s(2, 10, 22, 30);
                n.fpu_s(2, 4, 24, 28);
                n.fpu_s(2, 6, 24, 26);
                n.fpu_s(2, 8, 20, 30);
                n.fpu_s(1, 14, 10, 4);
                n.fpu_s(2, 10, 20, 28);
                n.fpu_s(2, 4, 22, 26);
                n.fpu_swc1(14, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(1, 16, 6, 8);
                n.fpu_s(2, 6, 14, 14);
                n.fpu_s(2, 8, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_s(1, 18, 10, 4);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_s(0, 10, 6, 8);
                cur_pc = 0x802D616C;
            }
            0x802D616C => {
                cyc += 3;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x74));
                n.r[31] = 0xFFFFFFFF802D6178u64;
                n.fpu_s(0, 12, 10, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6178(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6178 => {
                cyc += 33;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 0, 0);
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x74));
                n.r[1] = 0x3F800000u64;
                n.fpu_d(32, 2, 10, 0);
                n.fpu_s(2, 14, 14, 2);
                n.fpu_s(2, 12, 12, 2);
                n.fpu_s(2, 6, 4, 2);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_swc1(26, n.r[16] as u32);
                n.fpu_swc1(28, (n.r[16] as u32).wrapping_add(0x10));
                n.fpu_swc1(30, (n.r[16] as u32).wrapping_add(0x20));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(2, 10, 8, 26);
                n.fpu_s(2, 6, 4, 28);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_swc1(14, (n.r[16] as u32).wrapping_add(0x4));
                n.fpu_swc1(12, (n.r[16] as u32).wrapping_add(0x14));
                n.fpu_s(0, 8, 10, 6);
                n.fpu_s(2, 10, 4, 30);
                n.fpu_s(0, 6, 8, 10);
                n.fpu_s(7, 4, 6, 0);
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x30));
                n.cycles = cyc; n.pc = 0x802D61F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d61f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D61F8 => {
                cyc += 33;
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_swc1(14, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(2, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x24));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_swc1(20, (n.r[16] as u32).wrapping_add(0x8));
                n.fpu_s(2, 10, 14, 8);
                n.fpu_swc1(22, (n.r[16] as u32).wrapping_add(0x18));
                n.fpu_swc1(24, (n.r[16] as u32).wrapping_add(0x28));
                n.fpu_s(2, 4, 12, 6);
                n.fpu_s(0, 8, 10, 4);
                n.fpu_s(2, 6, 2, 0);
                n.fpu_mtc1(0, 0u32);
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0xC));
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x1C));
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x2C));
                n.fpu_s(0, 10, 8, 6);
                n.fpu_s(2, 8, 14, 20);
                n.fpu_s(2, 6, 12, 22);
                n.fpu_s(7, 4, 10, 0);
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x34));
                n.fpu_s(2, 4, 2, 24);
                n.fpu_s(0, 10, 8, 6);
                n.fpu_s(0, 8, 10, 4);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(7, 6, 8, 0);
                n.cycles = cyc; n.pc = 0x802D6278; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6278(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6278 => {
                cyc += 12;
                n.fpu_swc1(10, (n.r[16] as u32).wrapping_add(0x3C));
                n.fpu_swc1(6, (n.r[16] as u32).wrapping_add(0x38));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D62A8 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_mtc1(12, n.r[5] as u32);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.fpu_mtc1(16, n.r[7] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x84));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x90));
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.r[5] = n.fpu_mfc1(12);
                n.r[6] = n.fpu_mfc1(14);
                n.r[7] = n.fpu_mfc1(16);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF802D6304u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D5FF0; return;
            }
            0x802D6304 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6310u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x802D6310 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6320 => {
                cyc += 8;
                n.fpu_swc1(12, n.r[29] as u32);
                n.r[2] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[29] as u32);
                n.r[3] = ((n.r[2] as i32) >> 22) as i64 as u64;
                n.r[14] = n.r[3] & 0x1FFu64;
                n.r[1] = if (n.r[14] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[3] = n.r[14];
                if b_taken {
                    cur_pc = 0x802D63A0;
                } else {
                    cur_pc = 0x802D6340;
                }
            }
            0x802D6340 => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (230i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(33, 2, 4, 0);
                if b_taken {
                    cur_pc = 0x802D6398;
                } else {
                    cur_pc = 0x802D634C;
                }
            }
            0x802D634C => {
                cyc += 19;
                n.fpu_d(2, 12, 2, 2);
                n.r[3] = 0xFFFFFFFF80310000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDA20)) as i32 as i64 as u64;
                n.fpu_ldc1(6, (n.r[3] as u32).wrapping_add(0x20));
                n.fpu_ldc1(10, (n.r[3] as u32).wrapping_add(0x18));
                n.fpu_ldc1(4, (n.r[3] as u32).wrapping_add(0x10));
                n.fpu_d(2, 8, 6, 12);
                n.fpu_d(0, 16, 8, 10);
                n.fpu_ldc1(10, (n.r[3] as u32).wrapping_add(0x8));
                n.fpu_d(2, 18, 16, 12);
                n.fpu_d(0, 6, 18, 4);
                n.fpu_d(2, 8, 6, 12);
                n.fpu_d(0, 14, 10, 8);
                n.fpu_d(2, 16, 2, 12);
                n.fpu_d(2, 18, 16, 14);
                n.fpu_d(0, 4, 18, 2);
                let j_tgt = n.r[31] as u32;
                n.fpu_d(32, 0, 4, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6398 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.fpu_lwc1(0, n.r[29] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D63A0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (310i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.fpu_lwc1(4, n.r[29] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D64B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D63AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d63ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D63AC => {
                cyc += 12;
                n.fpu_lwc1(6, n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x25B8));
                n.fpu_s(33, 2, 6, 0);
                n.fpu_mtc1(9, 0u32);
                n.fpu_d(2, 0, 2, 10);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x3FE00000u64;
                n.fpu_d(62, 0, 8, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_mtc1(7, n.r[1] as u32);
                    cur_pc = 0x802D6404;
                } else {
                    cur_pc = 0x802D63DC;
                }
            }
            0x802D63DC => {
                cyc += 9;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(0, 18, 0, 16);
                n.fpu_d(13, 4, 18, 0);
                n.r[2] = n.fpu_mfc1(4);
                let b_taken = 0u64 == 0u64;
                n.fpu_mtc1(16, n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6420; return;
                } else {
                    cur_pc = 0x802D6400;
                }
            }
            0x802D6400 => {
                cyc += 2;
                n.fpu_mtc1(7, n.r[1] as u32);
                cur_pc = 0x802D6404;
            }
            0x802D6404 => {
                cyc += 8;
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(1, 10, 0, 6);
                n.fpu_d(13, 8, 10, 0);
                n.r[2] = n.fpu_mfc1(8);
                n.fpu_mtc1(16, n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802D6420; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6420 => {
                cyc += 25;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x25B0));
                n.fpu_w(33, 0, 16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x25A8));
                n.r[3] = 0xFFFFFFFF80310000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDA20)) as i32 as i64 as u64;
                n.fpu_d(2, 4, 0, 18);
                n.fpu_ldc1(8, (n.r[3] as u32).wrapping_add(0x20));
                n.fpu_ldc1(18, (n.r[3] as u32).wrapping_add(0x18));
                n.r[25] = n.r[2] & 0x1u64;
                n.fpu_d(2, 10, 0, 6);
                n.fpu_d(1, 2, 2, 4);
                n.fpu_d(1, 2, 2, 10);
                n.fpu_ldc1(10, (n.r[3] as u32).wrapping_add(0x10));
                n.fpu_d(2, 12, 2, 2);
                n.fpu_d(2, 16, 8, 12);
                n.fpu_d(0, 4, 16, 18);
                n.fpu_ldc1(18, (n.r[3] as u32).wrapping_add(0x8));
                n.fpu_d(2, 6, 4, 12);
                n.fpu_d(0, 8, 6, 10);
                n.fpu_d(2, 16, 8, 12);
                let b_taken = n.r[25] != 0u64;
                n.fpu_d(0, 14, 18, 16);
                if b_taken {
                    cur_pc = 0x802D649C;
                } else {
                    cur_pc = 0x802D6484;
                }
            }
            0x802D6484 => {
                cyc += 6;
                n.fpu_d(2, 4, 2, 12);
                n.fpu_d(2, 6, 4, 14);
                n.fpu_d(0, 10, 6, 2);
                let j_tgt = n.r[31] as u32;
                n.fpu_d(32, 0, 10, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D649C => {
                cyc += 7;
                n.fpu_d(2, 8, 2, 12);
                n.fpu_d(2, 18, 8, 14);
                n.fpu_d(0, 16, 18, 2);
                n.fpu_d(32, 0, 16, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(7, 0, 0, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D64B8 => {
                cyc += 4;
                n.fpu_s(50, 0, 4, 4);
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D64D4; return;
                } else {
                    cur_pc = 0x802D64C8;
                }
            }
            0x802D64C8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x21F0));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d64d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D64D4 => {
                cyc += 3;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x25A0));
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D64E0 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7760)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7760)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[14] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x10), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[5] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6550 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802D6564u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D6564 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[15] = n.r[14] & 0x1u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D658C;
                } else {
                    cur_pc = 0x802D6578;
                }
            }
            0x802D6578 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = n.r[25] | 0x8u64;
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[8] as u32);
                cur_pc = 0x802D658C;
            }
            0x802D658C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x2u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D65B4; return;
                } else {
                    cur_pc = 0x802D659C;
                }
            }
            0x802D659C => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF7u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & n.r[1];
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802D65B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d65b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D65B4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x4u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D65D8;
                } else {
                    cur_pc = 0x802D65C4;
                }
            }
            0x802D65C4 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = n.r[8] | 0x4u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[24] as u32);
                cur_pc = 0x802D65D8;
            }
            0x802D65D8 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x8u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802D6600;
                } else {
                    cur_pc = 0x802D65E8;
                }
            }
            0x802D65E8 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r[13] & n.r[1];
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[11] as u32);
                cur_pc = 0x802D6600;
            }
            0x802D6600 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x10u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D6624;
                } else {
                    cur_pc = 0x802D6610;
                }
            }
            0x802D6610 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r[24] | 0x10u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[25] as u32);
                cur_pc = 0x802D6624;
            }
            0x802D6624 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x20u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D664C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6634; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6634 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFEFu64;
                n.r[11] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[12] as u32);
                cur_pc = 0x802D664C;
            }
            0x802D664C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x40u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D668C;
                } else {
                    cur_pc = 0x802D665C;
                }
            }
            0x802D665C => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = n.r[25] | n.r[1];
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFCFFu64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r[10] & n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[11] as u32);
                cur_pc = 0x802D668C;
            }
            0x802D668C => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0x80u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D66D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D669C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d669c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D669C => {
                cyc += 16;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFE0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r[15] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r[11] & 0x300u64;
                n.r[12] = n.r[24] | n.r[9];
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[12] as u32);
                cur_pc = 0x802D66D8;
            }
            0x802D66D8 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[4] = n.r[16];
                n.r[15] = n.r16(n.r[13] as u32) as u64;
                n.r[25] = n.r[15] | 0x8u64;
                n.r[31] = 0xFFFFFFFF802D66F4u64;
                n.w16(n.r[13] as u32, n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D66F4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6710 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[10] = 0x2000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x802D6720;
            }
            0x802D6720 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D6720; return; }
                    cur_pc = 0x802D6720;
                } else {
                    cur_pc = 0x802D6730;
                }
            }
            0x802D6730 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6740 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D67C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6748; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6748(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6748 => {
                cyc += 4;
                n.r[11] = 0x2000u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D67C8;
                } else {
                    cur_pc = 0x802D6758;
                }
            }
            0x802D6758 => {
                cyc += 5;
                n.r[8] = n.r[4];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D67C0;
                } else {
                    cur_pc = 0x802D676C;
                }
            }
            0x802D676C => {
                cyc += 3;
                n.r[10] = n.r[8] & 0xFu64;
                let b_taken = n.r[10] == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D6790;
                } else {
                    cur_pc = 0x802D6778;
                }
            }
            0x802D6778 => {
                cyc += 5;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D67C0;
                } else {
                    cur_pc = 0x802D678C;
                }
            }
            0x802D678C => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802D6790;
            }
            0x802D6790 => {
                cyc += 3;
                n.r[10] = n.r[9] & 0xFu64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802D67B0;
                } else {
                    cur_pc = 0x802D679C;
                }
            }
            0x802D679C => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D67C0;
                } else {
                    cur_pc = 0x802D67B0;
                }
            }
            0x802D67B0 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D67B0; return; }
                    cur_pc = 0x802D67B0;
                } else {
                    cur_pc = 0x802D67C0;
                }
            }
            0x802D67C0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D67C8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D67D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d67d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D67D4 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D67D4; return; }
                    cur_pc = 0x802D67D4;
                } else {
                    cur_pc = 0x802D67E4;
                }
            }
            0x802D67E4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D67F0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802D680Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802D680C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802D682C;
                } else {
                    cur_pc = 0x802D681C;
                }
            }
            0x802D681C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802D684C;
                } else {
                    cur_pc = 0x802D682C;
                }
            }
            0x802D682C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D684C;
                } else {
                    cur_pc = 0x802D6840;
                }
            }
            0x802D6840 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D684Cu64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802DC370; return;
            }
            0x802D684C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x776C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    cur_pc = 0x802D6870;
                } else {
                    cur_pc = 0x802D6860;
                }
            }
            0x802D6860 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x776C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D68AC; return;
                } else {
                    cur_pc = 0x802D6870;
                }
            }
            0x802D6870 => {
                cyc += 5;
                n.r[17] = 0xFFFFFFFF80300000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x776C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D68AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6884 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[18] != n.r[11];
                if b_taken {
                    cur_pc = 0x802D689C;
                } else {
                    cur_pc = 0x802D6890;
                }
            }
            0x802D6890 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0xC), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x802D68AC;
                } else {
                    cur_pc = 0x802D689C;
                }
            }
            0x802D689C => {
                cyc += 4;
                n.r[17] = n.r[18];
                n.r[18] = n.r32((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[18] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D6884; return; }
                    cur_pc = 0x802D6884;
                } else {
                    cur_pc = 0x802D68AC;
                }
            }
            0x802D68AC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    cur_pc = 0x802D68C8;
                } else {
                    cur_pc = 0x802D68C0;
                }
            }
            0x802D68C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D68C8u64;
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            0x802D68C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D68D0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802D68D0 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D68F0 => {
                cyc += 9;
                n.fpu_swc1(12, n.r[29] as u32);
                n.r[2] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(6, n.r[29] as u32);
                n.fpu_lwc1(10, n.r[29] as u32);
                n.r[14] = ((n.r[2] as i32) >> 22) as i64 as u64;
                n.r[15] = n.r[14] & 0x1FFu64;
                n.r[1] = if (n.r[15] as i64) < (310i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.fpu_s(50, 0, 10, 10);
                    n.cycles = cyc; n.pc = 0x802D6A34; return;
                } else {
                    cur_pc = 0x802D6914;
                }
            }
            0x802D6914 => {
                cyc += 8;
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_s(60, 0, 4, 6);
                n.fpu_lwc1(0, n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_s(7, 0, 0, 0);
                    n.cycles = cyc; n.pc = 0x802D6940; return;
                } else {
                    cur_pc = 0x802D6934;
                }
            }
            0x802D6934 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 6, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6940; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D693C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d693c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D693C => {
                cyc += 2;
                n.fpu_s(7, 0, 0, 0);
                cur_pc = 0x802D6940;
            }
            0x802D6940 => {
                cyc += 11;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x2568));
                n.fpu_s(33, 12, 0, 0);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(2, 10, 12, 8);
                n.fpu_mtc1(5, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(0, 14, 10, 18);
                n.fpu_d(62, 0, 4, 14);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(1, 10, 14, 18);
                    cur_pc = 0x802D6984;
                } else {
                    cur_pc = 0x802D696C;
                }
            }
            0x802D696C => {
                cyc += 5;
                n.fpu_d(0, 6, 14, 18);
                n.fpu_d(13, 8, 6, 0);
                n.r[2] = n.fpu_mfc1(8);
                let b_taken = 0u64 == 0u64;
                n.fpu_mtc1(6, n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6994; return;
                } else {
                    cur_pc = 0x802D6980;
                }
            }
            0x802D6980 => {
                cyc += 2;
                n.fpu_d(1, 10, 14, 18);
                cur_pc = 0x802D6984;
            }
            0x802D6984 => {
                cyc += 5;
                n.fpu_d(13, 4, 10, 0);
                n.r[2] = n.fpu_mfc1(4);
                n.fpu_mtc1(6, n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802D6994; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6994(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6994 => {
                cyc += 26;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x2560));
                n.fpu_w(33, 8, 6);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x2558));
                n.r[3] = 0xFFFFFFFF80310000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDA70)) as i32 as i64 as u64;
                n.fpu_d(1, 0, 8, 18);
                n.r[8] = n.r[2] & 0x1u64;
                n.fpu_d(2, 4, 0, 10);
                n.fpu_ldc1(10, (n.r[3] as u32).wrapping_add(0x20));
                n.fpu_d(2, 8, 0, 6);
                n.fpu_ldc1(6, (n.r[3] as u32).wrapping_add(0x18));
                n.fpu_d(1, 2, 12, 4);
                n.fpu_d(1, 2, 2, 8);
                n.fpu_d(2, 14, 2, 2);
                n.fpu_d(2, 4, 10, 14);
                n.fpu_d(0, 8, 4, 6);
                n.fpu_ldc1(4, (n.r[3] as u32).wrapping_add(0x10));
                n.fpu_d(2, 10, 8, 14);
                n.fpu_d(0, 6, 10, 4);
                n.fpu_ldc1(10, (n.r[3] as u32).wrapping_add(0x8));
                n.fpu_d(2, 8, 6, 14);
                let b_taken = n.r[8] != 0u64;
                n.fpu_d(0, 16, 10, 8);
                if b_taken {
                    cur_pc = 0x802D6A14;
                } else {
                    cur_pc = 0x802D69FC;
                }
            }
            0x802D69FC => {
                cyc += 6;
                n.fpu_d(2, 4, 2, 14);
                n.fpu_d(2, 6, 4, 16);
                n.fpu_d(0, 10, 6, 2);
                let j_tgt = n.r[31] as u32;
                n.fpu_d(32, 0, 10, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6A14 => {
                cyc += 7;
                n.fpu_d(2, 8, 2, 14);
                n.fpu_d(2, 4, 8, 16);
                n.fpu_d(0, 6, 4, 2);
                n.fpu_d(32, 0, 6, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(7, 0, 0, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6A30 => {
                cyc += 2;
                n.fpu_s(50, 0, 10, 10);
                cur_pc = 0x802D6A34;
            }
            0x802D6A34 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6A4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6A40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6a40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6A40 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x21F0));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6A4C => {
                cyc += 3;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2550));
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6A60 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF802D0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6ACC)) as i32 as i64 as u64;
                n.r[7] = n.r[15];
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6A9Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DCBB0; return;
            }
            0x802D6A9C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802D6AB8;
                } else {
                    cur_pc = 0x802D6AAC;
                }
            }
            0x802D6AAC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8(n.r[8] as u32, 0u64 as u8);
                cur_pc = 0x802D6AB8;
            }
            0x802D6AB8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6ACC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6AF0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6af0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6AF0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6B10 => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.multu(n.r[7] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[3] = 0u64;
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[15] = n.r[2] & n.r[1];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D6B5C;
                } else {
                    cur_pc = 0x802D6B54;
                }
            }
            0x802D6B54 => {
                cyc += 3;
                n.r[3] = n.r[4];
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x802D6B5C;
            }
            0x802D6B5C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6B70 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.r[19] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.r[18] = n.r[4];
                n.r[14] = ((n.r[19] as i32) >> 16) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[19] = n.r[14];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D6BA4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6BA4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6BF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6BB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6bb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6BB4 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[17] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                let b_taken = n.r[19] != n.r[15];
                if b_taken {
                    cur_pc = 0x802D6BF0;
                } else {
                    cur_pc = 0x802D6BC4;
                }
            }
            0x802D6BC4 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    cur_pc = 0x802D6BDC;
                } else {
                    cur_pc = 0x802D6BCC;
                }
            }
            0x802D6BCC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[8] as u32);
                cur_pc = 0x802D6BDC;
            }
            0x802D6BDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6BE4u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D6BE4 => {
                cyc += 3;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D6BF0u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6BF0 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                n.r[16] = n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D6BB4; return; }
                    cur_pc = 0x802D6BB4;
                } else {
                    cur_pc = 0x802D6BF8;
                }
            }
            0x802D6BF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6C00u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6C00 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6C1C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.r[18] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF802D6C3Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6C3C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6C6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6C4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6c4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6C4C => {
                cyc += 3;
                n.r[17] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6C58u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D6C58 => {
                cyc += 3;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D6C64u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6C64 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                n.r[16] = n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D6C4C; return; }
                    cur_pc = 0x802D6C4C;
                } else {
                    cur_pc = 0x802D6C6C;
                }
            }
            0x802D6C6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6C74u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6C74 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6C8C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.r[4] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D6CACu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6CAC => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r[2];
                n.r[8] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[4] = n.r[8];
                if b_taken {
                    cur_pc = 0x802D6CD4;
                } else {
                    cur_pc = 0x802D6CC4;
                }
            }
            0x802D6CC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6CCCu64;
                n.r[4] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6CCC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6DA4; return;
                } else {
                    cur_pc = 0x802D6CD4;
                }
            }
            0x802D6CD4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D6CE4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6ce4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6CE4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802D6CF8u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDDE0; return;
            }
            0x802D6CF8 => {
                cyc += 5;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x7FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                let b_taken = n.r[7] != n.r[1];
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D6D14;
                } else {
                    cur_pc = 0x802D6D0C;
                }
            }
            0x802D6D0C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                cur_pc = 0x802D6D14;
            }
            0x802D6D14 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[5] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6D98; return;
                } else {
                    cur_pc = 0x802D6D28;
                }
            }
            0x802D6D28 => {
                cyc += 3;
                n.r[2] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D6D5C; return;
                } else {
                    cur_pc = 0x802D6D34;
                }
            }
            0x802D6D34 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[7] as u32);
                    cur_pc = 0x802D6D48;
                } else {
                    cur_pc = 0x802D6D3C;
                }
            }
            0x802D6D3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), 0u32);
                if b_taken {
                    cur_pc = 0x802D6D48;
                } else {
                    cur_pc = 0x802D6D44;
                }
            }
            0x802D6D44 => {
                cyc += 2;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[7] as u32);
                cur_pc = 0x802D6D48;
            }
            0x802D6D48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6D50u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6D50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6D98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6D58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6d58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6D58 => {
                cyc += 2;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802D6D5C;
            }
            0x802D6D5C => {
                cyc += 4;
                n.r[6] = n.r[2];
                n.r[1] = if (n.r[7] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[5] = n.r[2];
                    cur_pc = 0x802D6D90;
                } else {
                    cur_pc = 0x802D6D6C;
                }
            }
            0x802D6D6C => {
                cyc += 6;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[7] as u32);
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6D84u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6D84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D6D98;
                } else {
                    cur_pc = 0x802D6D8C;
                }
            }
            0x802D6D8C => {
                cyc += 2;
                n.r[5] = n.r[2];
                cur_pc = 0x802D6D90;
            }
            0x802D6D90 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6D28; return;
                } else {
                    cur_pc = 0x802D6D98;
                }
            }
            0x802D6D98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6DA0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6DA0 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D6DA4;
            }
            0x802D6DA4 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6DB0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D6DCCu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6dcc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6DCC => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = 0u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                    cur_pc = 0x802D6E18;
                } else {
                    cur_pc = 0x802D6DE8;
                }
            }
            0x802D6DE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6DF0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D6DF0 => {
                cyc += 4;
                n.r[4] = ((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6E00u64;
                n.r[6] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802DDDE0; return;
            }
            0x802D6E00 => {
                cyc += 3;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D6E0Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6E0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D6E1C;
                } else {
                    cur_pc = 0x802D6E14;
                }
            }
            0x802D6E14 => {
                cyc += 2;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802D6E18;
            }
            0x802D6E18 => {
                cyc += 2;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                cur_pc = 0x802D6E1C;
            }
            0x802D6E1C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D6E28u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6E28 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6e3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6E3C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[18] = n.r[4];
                n.r[19] = n.r[6];
                n.w32((n.r[4] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                n.w32(n.r[4] as u32, 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), 0u32);
                let b_taken = (n.r[6] as i64) <= 0;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x802D6E94;
                } else {
                    cur_pc = 0x802D6E78;
                }
            }
            0x802D6E78 => {
                cyc += 2;
                n.r[17] = n.r[5];
                cur_pc = 0x802D6E7C;
            }
            0x802D6E7C => {
                cyc += 3;
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D6E88u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D6E88 => {
                cyc += 3;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[16] != n.r[19];
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D6E7C; return; }
                    cur_pc = 0x802D6E7C;
                } else {
                    cur_pc = 0x802D6E94;
                }
            }
            0x802D6E94 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6EB0 => {
                cyc += 3;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    cur_pc = 0x802D6EC8;
                } else {
                    cur_pc = 0x802D6EBC;
                }
            }
            0x802D6EBC => {
                cyc += 4;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D6EC8;
            }
            0x802D6EC8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D6ED8; return;
                } else {
                    cur_pc = 0x802D6ED0;
                }
            }
            0x802D6ED0 => {
                cyc += 3;
                n.r[15] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6ED8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6ed8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6ED8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6EE0 => {
                cyc += 6;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32(n.r[4] as u32, n.r[14] as u32);
                n.r[2] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D6EFC;
                } else {
                    cur_pc = 0x802D6EF8;
                }
            }
            0x802D6EF8 => {
                cyc += 2;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[4] as u32);
                cur_pc = 0x802D6EFC;
            }
            0x802D6EFC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[5] as u32, n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6F04 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                cur_pc = 0x802D6F0C;
            }
            0x802D6F0C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802D6F30;
                } else {
                    cur_pc = 0x802D6F1C;
                }
            }
            0x802D6F1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6F24u64;
                n.cycles = cyc; n.pc = 0x802DDE60; return;
            }
            0x802D6F24 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x65C0), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D6F30;
            }
            0x802D6F30 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6F3C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6F48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6f48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6F48 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802D6F64;
                } else {
                    cur_pc = 0x802D6F58;
                }
            }
            0x802D6F58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D6F60u64;
                n.w32(n.r[2] as u32, n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D9FF0; return;
            }
            0x802D6F60 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D6F64;
            }
            0x802D6F64 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6F70 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[6] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[6] as u32);
                n.r[4] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D6F8Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6F8C => {
                cyc += 9;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r[2];
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[15] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF802D6FB0u64;
                n.w32(n.r[6] as u32, n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D6FB0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D6FC0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[8] = n.r[4];
                let b_taken = n.r[7] == 0u64;
                n.r[3] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7014; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D6FE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d6fe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D6FE4 => {
                cyc += 6;
                n.w32(n.r[5] as u32, n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.r[31] = 0xFFFFFFFF802D6FFCu64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D6FFC => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D700Cu64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D700C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7094; return;
                } else {
                    cur_pc = 0x802D7014;
                }
            }
            0x802D7014 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                n.r[4] = n.r[7];
                if b_taken {
                    cur_pc = 0x802D704C;
                } else {
                    cur_pc = 0x802D7020;
                }
            }
            0x802D7020 => {
                cyc += 5;
                n.w32(n.r[5] as u32, n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802D7034u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D7034 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D7044u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D7044 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7094; return;
                } else {
                    cur_pc = 0x802D704C;
                }
            }
            0x802D704C => {
                cyc += 3;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7098; return;
                } else {
                    cur_pc = 0x802D7058;
                }
            }
            0x802D7058 => {
                cyc += 2;
                n.r[24] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802D705C;
            }
            0x802D705C => {
                cyc += 4;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[1] = if (n.r[6] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D708C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D706C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d706c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D706C => {
                cyc += 3;
                n.r[9] = n.r32((n.r[7] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D708C;
                } else {
                    cur_pc = 0x802D7078;
                }
            }
            0x802D7078 => {
                cyc += 6;
                n.w32(n.r[5] as u32, n.r[7] as u32);
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                n.r[6] = n.r16((n.r[10] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D708C;
            }
            0x802D708C => {
                cyc += 2;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    n.r[24] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D705C; return;
                } else {
                    cur_pc = 0x802D7094;
                }
            }
            0x802D7094 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7098;
            }
            0x802D7098 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[2] = n.r[3];
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D70A8 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[14] = n.r16(n.r[6] as u32) as i16 as i64 as u64;
                n.r[16] = n.r[5];
                n.w16((n.r[5] as u32).wrapping_add(0x16), n.r[14] as u16);
                n.r[15] = n.r8((n.r[6] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[5] as u32).wrapping_add(0xC), 0u32);
                n.w16((n.r[5] as u32).wrapping_add(0x1A), n.r[15] as u16);
                n.r[24] = n.r16((n.r[6] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.w16((n.r[5] as u32).wrapping_add(0x14), 0u64 as u16);
                n.w32((n.r[5] as u32).wrapping_add(0x8), 0u32);
                n.w16((n.r[5] as u32).wrapping_add(0x18), n.r[24] as u16);
                n.r[6] = n.r16(n.r[6] as u32) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D70F4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6FC0; return;
            }
            0x802D70F4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D71D0; return;
                } else {
                    cur_pc = 0x802D7100;
                }
            }
            0x802D7100 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D71B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7108; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7108 => {
                cyc += 7;
                n.r[8] = 0x200u64;
                n.w32((n.r[25] as u32).wrapping_add(0xD8), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), 0u32);
                n.r[31] = 0xFFFFFFFF802D7124u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7124 => {
                cyc += 16;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0xBu64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[13] as u16);
                n.w32((n.r[2] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[6] = n.r[2];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D7164u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7164 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D716Cu64;
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D716C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D71BC; return;
                } else {
                    cur_pc = 0x802D7178;
                }
            }
            0x802D7178 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0xFu64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[13] as u16);
                n.w32(n.r[2] as u32, 0u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D71ACu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D71AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D71C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D71B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d71b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D71B4 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0xD8), 0u32);
                cur_pc = 0x802D71BC;
            }
            0x802D71BC => {
                cyc += 2;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x802D71C0;
            }
            0x802D71C0 => {
                cyc += 5;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[16] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x802D71D0;
            }
            0x802D71D0 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = if 0u64 < n.r[2] { 1 } else { 0 };
                n.r[2] = n.r[8];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D71F0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7280; return;
                } else {
                    cur_pc = 0x802D7210;
                }
            }
            0x802D7210 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7218u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7218 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D727C; return;
                } else {
                    cur_pc = 0x802D7220;
                }
            }
            0x802D7220 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xBu64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[11] as u16);
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802D7254u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9C28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7254(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7254 => {
                cyc += 10;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.w32((n.r[6] as u32).wrapping_add(0x10), n.r[2] as u32);
                n.w32(n.r[6] as u32, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D727Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D727C => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7280;
            }
            0x802D7280 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7290 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7310; return;
                } else {
                    cur_pc = 0x802D72AC;
                }
            }
            0x802D72AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D72B4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D72B4 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D730C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D72C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d72c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D72C0 => {
                cyc += 19;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xEu64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[5] = 0x3u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, 0u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[12] = n.r16((n.r[7] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0xA), n.r[12] as u16);
                n.r[13] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D730Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D730C => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7310;
            }
            0x802D7310 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7320 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7398; return;
                } else {
                    cur_pc = 0x802D733C;
                }
            }
            0x802D733C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7344u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7344 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7394; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7350; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7350(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7350 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xCu64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[5] = 0x3u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.w32(n.r[2] as u32, 0u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D7394u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7394 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7398;
            }
            0x802D7398 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D73B0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7428; return;
                } else {
                    cur_pc = 0x802D73CC;
                }
            }
            0x802D73CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D73D4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D73D4 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7424; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D73E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d73e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D73E0 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0x7u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[5] = 0x3u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.w32(n.r[2] as u32, 0u32);
                n.fpu_swc1(4, (n.r[2] as u32).wrapping_add(0xC));
                n.r[11] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D7424u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7424 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7428;
            }
            0x802D7428 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7440 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D74C8; return;
                } else {
                    cur_pc = 0x802D745C;
                }
            }
            0x802D745C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7464u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7464 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D74C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7470; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7470(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7470 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0x10u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[3] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[11] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D74A4;
                } else {
                    cur_pc = 0x802D749C;
                }
            }
            0x802D749C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802D74A8;
                } else {
                    cur_pc = 0x802D74A4;
                }
            }
            0x802D74A4 => {
                cyc += 2;
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[3] as u32);
                cur_pc = 0x802D74A8;
            }
            0x802D74A8 => {
                cyc += 7;
                n.w32(n.r[6] as u32, 0u32);
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D74C4u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D74C4 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D74C8;
            }
            0x802D74C8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D74E0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D754C; return;
                } else {
                    cur_pc = 0x802D74F8;
                }
            }
            0x802D74F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7500u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7500 => {
                cyc += 3;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7548; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D750C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d750c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D750C => {
                cyc += 15;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xFu64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.w32(n.r[2] as u32, 0u32);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D7548u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7548 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D754C;
            }
            0x802D754C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7560 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[6] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[4];
                n.r[7] = n.r[5];
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7604; return;
                } else {
                    cur_pc = 0x802D757C;
                }
            }
            0x802D757C => {
                cyc += 3;
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[4] = n.r[8];
                    n.cycles = cyc; n.pc = 0x802D75EC; return;
                } else {
                    cur_pc = 0x802D7588;
                }
            }
            0x802D7588 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D7594u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802D7594 => {
                cyc += 4;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7600; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D75A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d75a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D75A4 => {
                cyc += 15;
                n.r[24] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[11] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D75E0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D75E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D75FC;
                } else {
                    cur_pc = 0x802D75E8;
                }
            }
            0x802D75E8 => {
                cyc += 2;
                n.r[4] = n.r[8];
                cur_pc = 0x802D75EC;
            }
            0x802D75EC => {
                cyc += 3;
                n.r[5] = n.r[6];
                n.r[31] = 0xFFFFFFFF802D75F8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802D9C80; return;
            }
            0x802D75F8 => {
                cyc += 2;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802D75FC;
            }
            0x802D75FC => {
                cyc += 2;
                n.w32((n.r[7] as u32).wrapping_add(0x8), 0u32);
                cur_pc = 0x802D7600;
            }
            0x802D7600 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D7604;
            }
            0x802D7604 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7610 => {
                cyc += 4;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                let b_taken = (n.r[4] as i64) < 0;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D762C; return;
                } else {
                    cur_pc = 0x802D7620;
                }
            }
            0x802D7620 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2540));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7634; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D762C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d762c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D762C => {
                cyc += 3;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x253C));
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D7634;
            }
            0x802D7634 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                n.r[14] = n.r[4] & 0x1u64;
                if b_taken {
                    cur_pc = 0x802D7658;
                } else {
                    cur_pc = 0x802D763C;
                }
            }
            0x802D7638 => {
                cyc += 2;
                n.r[14] = n.r[4] & 0x1u64;
                cur_pc = 0x802D763C;
            }
            0x802D763C => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                n.r[15] = ((n.r[4] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D764C;
                } else {
                    cur_pc = 0x802D7644;
                }
            }
            0x802D7644 => {
                cyc += 3;
                n.fpu_s(2, 2, 2, 0);
                cur_pc = 0x802D764C;
            }
            0x802D764C => {
                cyc += 3;
                n.fpu_s(2, 0, 0, 0);
                let b_taken = n.r[15] != 0u64;
                n.r[4] = n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D7638; return; }
                    cur_pc = 0x802D7638;
                } else {
                    cur_pc = 0x802D7658;
                }
            }
            0x802D7658 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7660 => {
                cyc += 24;
                n.r[9] = n.cop0_r32(12, cyc);
                n.r[2] = n.r[9] & 0xFF01u64;
                n.r[10] = 0xFFFFFFFFA4300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = n.r[2] | n.r[10];
                n.r[1] = 0x3F0000u64;
                n.r[8] = n.r[4] & n.r[1];
                n.r[8] = ((n.r[8] as u32) >> 15) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2530)) as u64;
                n.r[1] = 0xFFFFFFFFA4300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[8] = n.r[4] & 0xFF01u64;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.r[1] = n.r[1] | 0xFFu64;
                n.r[9] = n.r[9] & n.r[1];
                n.r[9] = n.r[9] | n.r[8];
                n.cop0_w32(12, n.r[9] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d76c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D76C0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x11u64;
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D76E0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D76E0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D76F0 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r[4];
                n.r[8] = n.r[4];
                n.w32(n.r[5] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[3] = n.r[5];
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = 0x10u64;
                n.r[7] = n.r[5];
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D7720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7720(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7720 => {
                cyc += 21;
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[6] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x8A), n.r[10] as u8);
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xA6)) as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x9A), n.r[11] as u8);
                n.r[12] = n.r32((n.r[6] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[6] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x97)) as u64;
                cur_pc = 0x802D7770;
            }
            0x802D7770 => {
                cyc += 6;
                n.w8((n.r[7] as u32).wrapping_add(0x8B), n.r[15] as u8);
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0xA7)) as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x9B), n.r[24] as u8);
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[4];
                n.w32((n.r[3] as u32).wrapping_add(0xA8), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D7720; return; }
                    cur_pc = 0x802D7720;
                } else {
                    cur_pc = 0x802D7788;
                }
            }
            0x802D7788 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7790 => {
                cyc += 13;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[3] = n.r[4];
                n.r[7] = n.r[4];
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[6] = n.r[5];
                n.w32((n.r[4] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[24] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[5];
                n.w32((n.r[4] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802D77C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d77c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D77C0 => {
                cyc += 21;
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[9] = n.r32((n.r[6] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x8C)) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x96), n.r[10] as u8);
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x9A)) as u64;
                n.w8((n.r[7] as u32).wrapping_add(0xA6), n.r[11] as u8);
                n.r[12] = n.r32((n.r[6] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[13] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x8B)) as u64;
                cur_pc = 0x802D7810;
            }
            0x802D7810 => {
                cyc += 6;
                n.w8((n.r[7] as u32).wrapping_add(0x97), n.r[15] as u8);
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x9B)) as u64;
                n.w8((n.r[7] as u32).wrapping_add(0xA7), n.r[24] as u8);
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[4];
                n.w32((n.r[3] as u32).wrapping_add(0xB4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D77C0; return; }
                    cur_pc = 0x802D77C0;
                } else {
                    cur_pc = 0x802D7828;
                }
            }
            0x802D7828 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7830 => {
                cyc += 6;
                n.r[2] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x98)) as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[7] = n.r32((n.r[6] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7878; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7848; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7848(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7848 => {
                cyc += 11;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[6] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[7] as u32) as u64;
                n.r[24] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x58), n.r[24] as u32);
                n.r[25] = n.r8((n.r[2] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x98), n.r[14] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7874 => {
                cyc += 2;
                n.r[7] = n.r32((n.r[6] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x802D7878;
            }
            0x802D7878 => {
                cyc += 6;
                n.r[8] = 0xFEu64;
                n.r[3] = n.r8(n.r[7] as u32) as u64;
                n.r[24] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x18), n.r[24] as u32);
                let b_taken = n.r[8] != n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D78EC; return;
                } else {
                    cur_pc = 0x802D7890;
                }
            }
            0x802D7890 => {
                cyc += 5;
                n.r[4] = n.r8(n.r[24] as u32) as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x18), n.r[25] as u32);
                let b_taken = n.r[8] == n.r[4];
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D78EC; return;
                } else {
                    cur_pc = 0x802D78A4;
                }
            }
            0x802D78A4 => {
                cyc += 19;
                n.r[3] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[5] = n.r8(n.r[14] as u32) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32) << 8) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.w8((n.r[2] as u32).wrapping_add(0x98), n.r[5] as u8);
                n.r[7] = n.r32((n.r[6] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[7] as u32) as u64;
                n.r[24] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x58), n.r[24] as u32);
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x98)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x98), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x802D78EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d78ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D78EC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D78F4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = n.r[10];
                n.r[31] = 0xFFFFFFFF802D7908u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7908 => {
                cyc += 3;
                n.r[14] = n.r[2] & 0x80u64;
                let b_taken = n.r[14] == 0u64;
                n.r[9] = n.r[2];
                if b_taken {
                    cur_pc = 0x802D7938;
                } else {
                    cur_pc = 0x802D7914;
                }
            }
            0x802D7914 => {
                cyc += 2;
                n.r[9] = n.r[2] & 0x7Fu64;
                cur_pc = 0x802D7918;
            }
            0x802D7918 => {
                cyc += 3;
                n.r[4] = n.r[10];
                n.r[31] = 0xFFFFFFFF802D7924u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7924 => {
                cyc += 5;
                n.r[15] = ((n.r[9] as u32) << 7) as i32 as i64 as u64;
                n.r[24] = n.r[2] & 0x7Fu64;
                n.r[25] = n.r[2] & 0x80u64;
                let b_taken = n.r[25] != 0u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D7918; return; }
                    cur_pc = 0x802D7918;
                } else {
                    cur_pc = 0x802D7938;
                }
            }
            0x802D7938 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r[9];
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D794C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7954 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = n.r[5];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[12] = n.r[4];
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = 0x10u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D7980;
            }
            0x802D7980 => {
                cyc += 4;
                n.r[15] = ((n.r[14] as u32) >> (n.r[2] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D79CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7990; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7990(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7990 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                    cur_pc = 0x802D79B4;
                } else {
                    cur_pc = 0x802D79A4;
                }
            }
            0x802D79A4 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0xB8), n.r[24] as u32);
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                cur_pc = 0x802D79B4;
            }
            0x802D79B4 => {
                cyc += 3;
                n.r[1] = if n.r[4] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                    cur_pc = 0x802D79CC;
                } else {
                    cur_pc = 0x802D79C0;
                }
            }
            0x802D79C0 => {
                cyc += 4;
                n.r[9] = n.r[4];
                n.r[11] = n.r[2];
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802D79CC;
            }
            0x802D79CC => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[5];
                if b_taken {
                    n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7980; return;
                } else {
                    cur_pc = 0x802D79D4;
                }
            }
            0x802D79D4 => {
                cyc += 3;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D79E0u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D79E0 => {
                cyc += 4;
                n.r[1] = 0xFFu64;
                n.r[10] = n.r[2] & 0xFFu64;
                let b_taken = n.r[2] != n.r[1];
                n.r[3] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7B54; return;
                } else {
                    cur_pc = 0x802D79F0;
                }
            }
            0x802D79F0 => {
                cyc += 3;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D79FCu64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D79FC => {
                cyc += 4;
                n.r[1] = 0x51u64;
                n.r[6] = n.r[2] & 0xFFu64;
                let b_taken = n.r[2] != n.r[1];
                n.r[3] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7A58; return;
                } else {
                    cur_pc = 0x802D7A0C;
                }
            }
            0x802D7A0C => {
                cyc += 7;
                n.r[25] = 0x3u64;
                n.w16(n.r[16] as u32, n.r[25] as u16);
                n.w8((n.r[16] as u32).wrapping_add(0x8), n.r[10] as u8);
                n.w8((n.r[16] as u32).wrapping_add(0x9), n.r[6] as u8);
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D7A28u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7a28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7A28 => {
                cyc += 4;
                n.w8((n.r[16] as u32).wrapping_add(0xB), n.r[2] as u8);
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D7A38u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7A38 => {
                cyc += 4;
                n.w8((n.r[16] as u32).wrapping_add(0xC), n.r[2] as u8);
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D7A48u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7A48 => {
                cyc += 4;
                n.w8((n.r[16] as u32).wrapping_add(0xD), n.r[2] as u8);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0xA8), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7A58;
                }
            }
            0x802D7A58 => {
                cyc += 3;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[3] != n.r[1];
                if b_taken {
                    n.r[1] = 0x2Eu64;
                    cur_pc = 0x802D7A98;
                } else {
                    cur_pc = 0x802D7A64;
                }
            }
            0x802D7A64 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[25] = ((n.r[24] as u32) << (n.r[11] as u32 & 31)) as i32 as i64 as u64;
                n.r[14] = n.r[15] ^ n.r[25];
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802D7A88;
                } else {
                    cur_pc = 0x802D7A7C;
                }
            }
            0x802D7A7C => {
                cyc += 3;
                n.r[15] = 0x12u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[16] as u32, n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7A88;
                }
            }
            0x802D7A88 => {
                cyc += 3;
                n.r[25] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[16] as u32, n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7A94;
                }
            }
            0x802D7A94 => {
                cyc += 2;
                n.r[1] = 0x2Eu64;
                cur_pc = 0x802D7A98;
            }
            0x802D7A98 => {
                cyc += 2;
                let b_taken = n.r[3] != n.r[1];
                n.r[4] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7AC8; return;
                } else {
                    cur_pc = 0x802D7AA0;
                }
            }
            0x802D7AA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7AA8u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7aa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7AA8 => {
                cyc += 3;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D7AB4u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7AB4 => {
                cyc += 5;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0xA8), 0u64 as u8);
                n.r[24] = 0x13u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[16] as u32, n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7AC8;
                }
            }
            0x802D7AC8 => {
                cyc += 3;
                n.r[1] = 0x2Du64;
                let b_taken = n.r[3] != n.r[1];
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7AD4;
                }
            }
            0x802D7AD4 => {
                cyc += 8;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[13] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x1)) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_sub(0x1)) as u64;
                if b_taken {
                    cur_pc = 0x802D7B00;
                } else {
                    cur_pc = 0x802D7AF4;
                }
            }
            0x802D7AF4 => {
                cyc += 3;
                n.w8(n.r[2] as u32, n.r[5] as u8);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x18), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7B40; return;
                } else {
                    cur_pc = 0x802D7B00;
                }
            }
            0x802D7B00 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[14] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D7B0C;
                } else {
                    cur_pc = 0x802D7B08;
                }
            }
            0x802D7B08 => {
                cyc += 2;
                n.w8(n.r[2] as u32, n.r[14] as u8);
                cur_pc = 0x802D7B0C;
            }
            0x802D7B0C => {
                cyc += 14;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[3] as u32) << 24) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[3] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D7B40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7b40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7B40 => {
                cyc += 5;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0xA8), 0u64 as u8);
                n.r[24] = 0x14u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[16] as u32, n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7B54;
                }
            }
            0x802D7B54 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[25] = n.r[3] & 0x80u64;
                let b_taken = n.r[25] == 0u64;
                n.w16(n.r[16] as u32, n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x802D7B84;
                } else {
                    cur_pc = 0x802D7B64;
                }
            }
            0x802D7B64 => {
                cyc += 4;
                n.w8((n.r[16] as u32).wrapping_add(0x8), n.r[10] as u8);
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802D7B74u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7B74 => {
                cyc += 4;
                n.w8((n.r[16] as u32).wrapping_add(0x9), n.r[2] as u8);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0xA8), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x802D7B94;
                } else {
                    cur_pc = 0x802D7B84;
                }
            }
            0x802D7B84 => {
                cyc += 5;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0xA8)) as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x9), n.r[2] as u8);
                n.w8((n.r[16] as u32).wrapping_add(0x8), n.r[15] as u8);
                cur_pc = 0x802D7B94;
            }
            0x802D7B94 => {
                cyc += 5;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0xC0u64;
                n.r[25] = n.r[2] & 0xF0u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0xD0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BEC; return;
                } else {
                    cur_pc = 0x802D7BA8;
                }
            }
            0x802D7BA8 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                n.r[4] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BEC; return;
                } else {
                    cur_pc = 0x802D7BB0;
                }
            }
            0x802D7BB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7BB8u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D7830; return;
            }
            0x802D7BB8 => {
                cyc += 6;
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0x90u64;
                n.w8((n.r[16] as u32).wrapping_add(0xA), n.r[2] as u8);
                n.r[24] = n.r[14] & 0xF0u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[10] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7BF0; return;
                } else {
                    cur_pc = 0x802D7BD0;
                }
            }
            0x802D7BD0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802D7BDCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D78F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7bdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7BDC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_add(0xC), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x802D7BF0;
                } else {
                    cur_pc = 0x802D7BEC;
                }
            }
            0x802D7BEC => {
                cyc += 2;
                n.w8((n.r[16] as u32).wrapping_add(0xA), 0u64 as u8);
                cur_pc = 0x802D7BF0;
            }
            0x802D7BF0 => {
                cyc += 11;
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[1] = 0x12u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.r[14] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[10] = n.r[12];
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.r[14] = 0x1u64;
                    cur_pc = 0x802D7C34;
                } else {
                    cur_pc = 0x802D7C1C;
                }
            }
            0x802D7C1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D7C24u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D78F4; return;
            }
            0x802D7C24 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0xB8), n.r[25] as u32);
                n.r[14] = 0x1u64;
                cur_pc = 0x802D7C34;
            }
            0x802D7C34 => {
                cyc += 6;
                n.w32((n.r[12] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7c4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7C4C => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[16] = n.r[4];
                n.r[20] = n.r[5];
                n.w32(n.r[4] as u32, n.r[5] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[17] = n.r[4];
                n.r[18] = 0u64;
                n.r[19] = 0x10u64;
                n.r[13] = 0u64;
                n.r[12] = n.r[4];
                cur_pc = 0x802D7C9C;
            }
            0x802D7C9C => {
                cyc += 10;
                n.w8((n.r[17] as u32).wrapping_add(0xA8), 0u64 as u8);
                n.w32((n.r[12] as u32).wrapping_add(0x58), 0u32);
                n.w8((n.r[17] as u32).wrapping_add(0x98), 0u64 as u8);
                n.r[15] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[14] = ((n.r[20] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D7CE8;
                } else {
                    cur_pc = 0x802D7CC4;
                }
            }
            0x802D7CC4 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r[16];
                n.r[11] = n.r[13];
                n.r[24] = n.r[25] | n.r[15];
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D7CE0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D78F4; return;
            }
            0x802D7CE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0xB8), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7CEC; return;
                } else {
                    cur_pc = 0x802D7CE8;
                }
            }
            0x802D7CE8 => {
                cyc += 2;
                n.w32((n.r[12] as u32).wrapping_add(0x18), 0u32);
                n.cycles = cyc; n.pc = 0x802D7CEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7cec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7CEC => {
                cyc += 5;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[19];
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7C9C; return;
                } else {
                    cur_pc = 0x802D7D00;
                }
            }
            0x802D7D00 => {
                cyc += 9;
                n.r[25] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[15] = n.r32((n.r[25] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                let b_taken = (n.r[15] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    cur_pc = 0x802D7D30;
                } else {
                    cur_pc = 0x802D7D24;
                }
            }
            0x802D7D24 => {
                cyc += 4;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                cur_pc = 0x802D7D30;
            }
            0x802D7D30 => {
                cyc += 12;
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(3, 10, 4, 6);
                n.fpu_d(32, 8, 10, 0);
                n.fpu_swc1(8, (n.r[16] as u32).wrapping_add(0x8));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7d60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7D60 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[17] = n.r[5];
                n.r[19] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[7] = n.r[4];
                n.r[18] = n.r[6];
                n.r[5] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D7D9Cu64;
                n.r[4] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D7C4C; return;
            }
            0x802D7D9C => {
                cyc += 5;
                n.r[21] = 0x4u64;
                n.r[20] = ((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[16] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                cur_pc = 0x802D7DAC;
            }
            0x802D7DAC => {
                cyc += 10;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[3] = n.r[4];
                n.w32(n.r[17] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[2] = n.r[17];
                n.r[5] = n.r[17];
                n.w32((n.r[17] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D7DD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7dd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7DD0 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[3] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[3] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x94)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x88), n.r[10] as u8);
                n.r[11] = n.r8((n.r[4] as u32).wrapping_add(0xA4)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x98), n.r[11] as u8);
                n.r[12] = n.r32((n.r[3] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x9C), n.r[12] as u32);
                n.r[13] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[3] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x95)) as u64;
                cur_pc = 0x802D7E1C;
            }
            0x802D7E1C => {
                cyc += 5;
                n.w8((n.r[5] as u32).wrapping_add(0x89), n.r[15] as u8);
                n.r[24] = n.r8((n.r[4] as u32).wrapping_add(0xA5)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x99), n.r[24] as u8);
                n.r[25] = n.r32((n.r[3] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                cur_pc = 0x802D7E2C;
            }
            0x802D7E2C => {
                cyc += 10;
                n.w32((n.r[2] as u32).wrapping_add(0xA0), n.r[25] as u32);
                n.r[8] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[3] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x96)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x8A), n.r[10] as u8);
                n.r[11] = n.r8((n.r[4] as u32).wrapping_add(0xA6)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x9A), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x802D7E50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7E50 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[3] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[3] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[14] = n.r32((n.r[3] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x97)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x8B), n.r[15] as u8);
                n.r[24] = n.r8((n.r[4] as u32).wrapping_add(0xA7)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x9B), n.r[24] as u8);
                n.r[25] = n.r32((n.r[3] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[16];
                n.w32((n.r[2] as u32).wrapping_add(0xA8), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7DD0; return;
                } else {
                    cur_pc = 0x802D7E84;
                }
            }
            0x802D7E84 => {
                cyc += 3;
                n.r[4] = n.r[19];
                n.r[31] = 0xFFFFFFFF802D7E90u64;
                n.r[5] = n.r[20];
                n.cycles = cyc; n.pc = 0x802D7954; return;
            }
            0x802D7E90 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x140)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[21];
                n.r[1] = if n.r[9] < n.r[18] { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802D7EA8;
                } else {
                    cur_pc = 0x802D7EA0;
                }
            }
            0x802D7EA0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D7DAC; return;
                } else {
                    cur_pc = 0x802D7EA8;
                }
            }
            0x802D7EA8 => {
                cyc += 9;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7ECC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7ED4 => {
                cyc += 11;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x24B0));
                n.fpu_s(33, 4, 12, 0);
                n.fpu_mtc1(10, n.r[15] as u32);
                n.fpu_d(2, 8, 4, 6);
                n.r[1] = 0x41F00000u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.fpu_w(33, 16, 10);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D7F10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7F00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7f00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7F00 => {
                cyc += 5;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(0, 16, 16, 18);
                cur_pc = 0x802D7F10;
            }
            0x802D7F10 => {
                cyc += 5;
                n.fpu_mtc1(6, n.r[6] as u32);
                n.fpu_d(2, 4, 8, 16);
                n.r[1] = 0x41F00000u64;
                let b_taken = (n.r[6] as i64) >= 0;
                n.fpu_w(33, 10, 6);
                if b_taken {
                    cur_pc = 0x802D7F34;
                } else {
                    cur_pc = 0x802D7F24;
                }
            }
            0x802D7F24 => {
                cyc += 5;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(0, 10, 10, 18);
                cur_pc = 0x802D7F34;
            }
            0x802D7F34 => {
                cyc += 12;
                n.fpu_d(3, 8, 4, 10);
                n.r[2] = 0x1u64;
                n.r[1] = 0x41E00000u64;
                n.r[24] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(36, 16, 8, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[2] = n.fpu_mfc1(16);
                    n.cycles = cyc; n.pc = 0x802D7FB8; return;
                } else {
                    cur_pc = 0x802D7F64;
                }
            }
            0x802D7F64 => {
                cyc += 13;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.fpu_d(1, 16, 8, 16);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(36, 16, 16, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.fpu_ctc1(31, n.r[24] as u32);
                    n.cycles = cyc; n.pc = 0x802D7FAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D7F98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d7f98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D7F98 => {
                cyc += 4;
                n.r[2] = n.fpu_mfc1(16);
                n.fpu_ctc1(31, n.r[24] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[2] | n.r[1];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7FA8 => {
                cyc += 2;
                n.fpu_ctc1(31, n.r[24] as u32);
                cur_pc = 0x802D7FAC;
            }
            0x802D7FAC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7FB4 => {
                cyc += 2;
                n.r[2] = n.fpu_mfc1(16);
                cur_pc = 0x802D7FB8;
            }
            0x802D7FB8 => {
                cyc += 3;
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    n.fpu_ctc1(31, n.r[24] as u32);
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D7FAC; return; }
                    cur_pc = 0x802D7FAC;
                } else {
                    cur_pc = 0x802D7FC4;
                }
            }
            0x802D7FC4 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[24] as u32);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D7FD0 => {
                cyc += 6;
                n.fpu_mtc1(4, n.r[5] as u32);
                n.fpu_mtc1(8, n.r[6] as u32);
                n.r[1] = 0x4F800000u64;
                n.fpu_w(32, 6, 4);
                let b_taken = (n.r[6] as i64) >= 0;
                n.fpu_w(32, 10, 8);
                if b_taken {
                    cur_pc = 0x802D7FF4;
                } else {
                    cur_pc = 0x802D7FE8;
                }
            }
            0x802D7FE8 => {
                cyc += 4;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                cur_pc = 0x802D7FF4;
            }
            0x802D7FF4 => {
                cyc += 8;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.fpu_s(2, 18, 6, 10);
                n.r[1] = 0x4F800000u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_s(33, 4, 18, 0);
                let b_taken = (n.r[15] as i64) >= 0;
                n.fpu_w(32, 16, 8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8020; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

