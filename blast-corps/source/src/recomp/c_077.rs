// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80280FE8 {
            if v_pc < 0x802807D8 {
                if v_pc < 0x802803D4 {
                    if v_pc < 0x802801DC {
                        if v_pc >= 0x80280000 && v_pc <= 0x8028006C { f_80280000(n); }
                        else                         if v_pc >= 0x802800A4 && v_pc <= 0x80280128 { f_802800a4(n); }
                        else                         if v_pc >= 0x8028013C && v_pc <= 0x802801D0 { f_8028013c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802801DC && v_pc <= 0x80280238 { f_802801dc(n); }
                        else                         if v_pc >= 0x80280244 && v_pc <= 0x802802C4 { f_80280244(n); }
                        else                         if v_pc >= 0x802802D4 && v_pc <= 0x802802D4 { f_802802d4(n); }
                        else                         if v_pc >= 0x80280354 && v_pc <= 0x80280354 { f_80280354(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80280590 {
                        if v_pc >= 0x802803D4 && v_pc <= 0x802803D4 { f_802803d4(n); }
                        else                         if v_pc >= 0x80280454 && v_pc <= 0x802804D4 { f_80280454(n); }
                        else                         if v_pc >= 0x802804DC && v_pc <= 0x80280504 { f_802804dc(n); }
                        else                         if v_pc >= 0x80280510 && v_pc <= 0x80280584 { f_80280510(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80280590 && v_pc <= 0x80280604 { f_80280590(n); }
                        else                         if v_pc >= 0x80280610 && v_pc <= 0x80280684 { f_80280610(n); }
                        else                         if v_pc >= 0x80280690 && v_pc <= 0x80280710 { f_80280690(n); }
                        else                         if v_pc >= 0x8028072C && v_pc <= 0x802807AC { f_8028072c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80280BD0 {
                    if v_pc < 0x802809BC {
                        if v_pc >= 0x802807D8 && v_pc <= 0x80280868 { f_802807d8(n); }
                        else                         if v_pc >= 0x80280874 && v_pc <= 0x802808D0 { f_80280874(n); }
                        else                         if v_pc >= 0x802808FC && v_pc <= 0x8028095C { f_802808fc(n); }
                        else                         if v_pc >= 0x8028098C && v_pc <= 0x8028098C { f_8028098c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802809BC && v_pc <= 0x802809BC { f_802809bc(n); }
                        else                         if v_pc >= 0x80280A3C && v_pc <= 0x80280AB0 { f_80280a3c(n); }
                        else                         if v_pc >= 0x80280AD0 && v_pc <= 0x80280B30 { f_80280ad0(n); }
                        else                         if v_pc >= 0x80280B50 && v_pc <= 0x80280BB0 { f_80280b50(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80280DD0 {
                        if v_pc >= 0x80280BD0 && v_pc <= 0x80280C30 { f_80280bd0(n); }
                        else                         if v_pc >= 0x80280C50 && v_pc <= 0x80280CB0 { f_80280c50(n); }
                        else                         if v_pc >= 0x80280CD0 && v_pc <= 0x80280D30 { f_80280cd0(n); }
                        else                         if v_pc >= 0x80280D50 && v_pc <= 0x80280DB0 { f_80280d50(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80280DD0 && v_pc <= 0x80280E30 { f_80280dd0(n); }
                        else                         if v_pc >= 0x80280E50 && v_pc <= 0x80280EB0 { f_80280e50(n); }
                        else                         if v_pc >= 0x80280ED0 && v_pc <= 0x80280F34 { f_80280ed0(n); }
                        else                         if v_pc >= 0x80280F68 && v_pc <= 0x80280F68 { f_80280f68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80281804 {
                if v_pc < 0x8028141C {
                    if v_pc < 0x80281208 {
                        if v_pc >= 0x80280FE8 && v_pc <= 0x80280FE8 { f_80280fe8(n); }
                        else                         if v_pc >= 0x80281068 && v_pc <= 0x80281068 { f_80281068(n); }
                        else                         if v_pc >= 0x802810E8 && v_pc <= 0x802810E8 { f_802810e8(n); }
                        else                         if v_pc >= 0x80281168 && v_pc <= 0x80281200 { f_80281168(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80281208 && v_pc <= 0x80281280 { f_80281208(n); }
                        else                         if v_pc >= 0x80281288 && v_pc <= 0x802812EC { f_80281288(n); }
                        else                         if v_pc >= 0x802812F0 && v_pc <= 0x802812F0 { f_802812f0(n); }
                        else                         if v_pc >= 0x80281370 && v_pc <= 0x802813F0 { f_80281370(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802815EC {
                        if v_pc >= 0x8028141C && v_pc <= 0x8028141C { f_8028141c(n); }
                        else                         if v_pc >= 0x8028145C && v_pc <= 0x8028145C { f_8028145c(n); }
                        else                         if v_pc >= 0x802814DC && v_pc <= 0x80281524 { f_802814dc(n); }
                        else                         if v_pc >= 0x80281560 && v_pc <= 0x802815B0 { f_80281560(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802815EC && v_pc <= 0x8028163C { f_802815ec(n); }
                        else                         if v_pc >= 0x80281678 && v_pc <= 0x802816C8 { f_80281678(n); }
                        else                         if v_pc >= 0x80281704 && v_pc <= 0x80281748 { f_80281704(n); }
                        else                         if v_pc >= 0x80281784 && v_pc <= 0x802817C8 { f_80281784(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80281BF0 {
                    if v_pc < 0x80281A28 {
                        if v_pc >= 0x80281804 && v_pc <= 0x80281848 { f_80281804(n); }
                        else                         if v_pc >= 0x80281884 && v_pc <= 0x802818C8 { f_80281884(n); }
                        else                         if v_pc >= 0x80281904 && v_pc <= 0x80281948 { f_80281904(n); }
                        else                         if v_pc >= 0x80281984 && v_pc <= 0x80281A04 { f_80281984(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80281A28 && v_pc <= 0x80281A88 { f_80281a28(n); }
                        else                         if v_pc >= 0x80281AAC && v_pc <= 0x80281AAC { f_80281aac(n); }
                        else                         if v_pc >= 0x80281B2C && v_pc <= 0x80281B6C { f_80281b2c(n); }
                        else                         if v_pc >= 0x80281B70 && v_pc <= 0x80281BEC { f_80281b70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80281E50 {
                        if v_pc >= 0x80281BF0 && v_pc <= 0x80281C5C { f_80281bf0(n); }
                        else                         if v_pc >= 0x80281C94 && v_pc <= 0x80281D0C { f_80281c94(n); }
                        else                         if v_pc >= 0x80281D20 && v_pc <= 0x80281D90 { f_80281d20(n); }
                        else                         if v_pc >= 0x80281DA4 && v_pc <= 0x80281E44 { f_80281da4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80281E50 && v_pc <= 0x80281E5C { f_80281e50(n); }
                        else                         if v_pc >= 0x80281EDC && v_pc <= 0x80281EDC { f_80281edc(n); }
                        else                         if v_pc >= 0x80281F5C && v_pc <= 0x80281F5C { f_80281f5c(n); }
                        else                         if v_pc >= 0x80281FDC && v_pc <= 0x80281FDC { f_80281fdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80280000 || nxt > 0x80281FDC { return; }
    }
}

pub fn f_80280000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280000 => {
                cyc += 27;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r[13] & 0xFFu64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[9] = n.r[24] & 0xFFu64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & 0xFFu64;
                n.r[11] = n.r[8] | n.r[14];
                n.r[13] = n.r[11] | n.r[15];
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232B)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802800A4; return;
                } else {
                    cur_pc = 0x8028006C;
                }
            }
            0x8028006C => {
                cyc += 14;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[6] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802800A4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802802D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802800a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802800A4 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[24] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FF64; return;
                } else {
                    cur_pc = 0x802800CC;
                }
            }
            0x802800CC => {
                cyc += 23;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[9] as u32);
                let b_taken = n.r[14] != n.r[10];
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028013C; return;
                } else {
                    cur_pc = 0x80280128;
                }
            }
            0x80280128 => {
                cyc += 6;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028013C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028013c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028013C => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802801B8;
                } else {
                    cur_pc = 0x80280158;
                }
            }
            0x80280158 => {
                cyc += 20;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xFE)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x102)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x106)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x100)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x104)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x108)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF802801A8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8028072C; return;
            }
            0x802801A8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), 0u32);
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                cur_pc = 0x802801B8;
            }
            0x802801B8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[10];
                if b_taken {
                    cur_pc = 0x802801D0;
                } else {
                    cur_pc = 0x802801C8;
                }
            }
            0x802801C8 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x117), n.r[13] as u8);
                cur_pc = 0x802801D0;
            }
            0x802801D0 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x117)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F9DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802801DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802801dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802801DC => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280244; return;
                } else {
                    cur_pc = 0x802801E8;
                }
            }
            0x802801E8 => {
                cyc += 20;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xFE)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x102)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x106)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x100)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x104)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x108)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80280238u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8028072C; return;
            }
            0x80280238 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80280244; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280244(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280244 => {
                cyc += 30;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x1001u64;
                n.r[9] = 0x10000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802802B8;
            }
            0x802802B8 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                cur_pc = 0x802802C4;
            }
            0x802802C4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802802d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802802D4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[7] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[6] as u32);
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_swc1(6, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280354(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280354 => {
                cyc += 33;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(10, (n.r[25] as u32).wrapping_add(0x4));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[25] as u32);
                n.fpu_w(32, 18, 16);
                n.fpu_swc1(18, (n.r[14] as u32).wrapping_add(0x8));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802803D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802803d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802803D4 => {
                cyc += 33;
                n.fpu_w(32, 6, 4);
                n.fpu_swc1(6, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(10, (n.r[9] as u32).wrapping_add(0x4));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.cycles = cyc; n.pc = 0x80280454; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280454 => {
                cyc += 33;
                n.fpu_swc1(18, (n.r[11] as u32).wrapping_add(0x8));
                n.fpu_lwc1(4, (n.r[15] as u32).wrapping_add(0x4));
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x8));
                n.fpu_lwc1(10, (n.r[12] as u32).wrapping_add(0x4));
                n.fpu_lwc1(16, (n.r[15] as u32).wrapping_add(0x8));
                n.fpu_s(2, 8, 4, 6);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(1, 4, 8, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(10, n.r[12] as u32);
                n.fpu_lwc1(6, (n.r[15] as u32).wrapping_add(0x8));
                n.fpu_lwc1(18, n.r[15] as u32);
                n.fpu_lwc1(8, (n.r[12] as u32).wrapping_add(0x8));
                n.fpu_s(2, 16, 6, 10);
                n.fpu_s(2, 6, 8, 18);
                n.fpu_s(1, 10, 16, 6);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(18, (n.r[12] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, n.r[15] as u32);
                n.fpu_lwc1(6, n.r[12] as u32);
                n.fpu_s(2, 16, 8, 18);
                n.fpu_lwc1(8, (n.r[15] as u32).wrapping_add(0x4));
                n.fpu_s(2, 18, 6, 8);
                n.fpu_s(1, 6, 16, 18);
                n.fpu_s(2, 8, 4, 4);
                n.fpu_s(2, 16, 10, 10);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 4, 6, 6);
                n.fpu_s(0, 18, 8, 16);
                cur_pc = 0x802804D4;
            }
            0x802804D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802804DCu64;
                n.fpu_s(0, 12, 18, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802804dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802804DC => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x18));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 8, 10, 0);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280510; return;
                } else {
                    cur_pc = 0x80280504;
                }
            }
            0x80280504 => {
                cyc += 4;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80280510; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280510 => {
                cyc += 30;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.r[1] = 0x405E0000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 10, 4, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_d(3, 8, 18, 10);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x20));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_d(32, 16, 8, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 4, 6, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(2, 10, 18, 16);
                n.fpu_s(2, 6, 8, 16);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(13, 18, 4, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[13] = n.fpu_mfc1(18);
                n.r[8] = ((n.r[13] as u32) << 24) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as i32) >> 24) as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC), n.r[14] as u8);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                cur_pc = 0x80280584;
            }
            0x80280584 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 10, 0);
                n.cycles = cyc; n.pc = 0x80280590; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280590(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280590 => {
                cyc += 30;
                n.r[10] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.fpu_mfc1(8);
                n.r[25] = ((n.r[15] as u32) << 24) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as i32) >> 24) as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xD), n.r[13] as u8);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 16, 0);
                n.r[8] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(6);
                n.r[12] = ((n.r[11] as u32) << 24) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as i32) >> 24) as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0xE), n.r[15] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xF), 0u64 as u8);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 4, 0);
                n.r[9] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80280604;
            }
            0x80280604 => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(18);
                n.r[25] = ((n.r[24] as u32) << 24) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280610(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280610 => {
                cyc += 30;
                n.r[8] = ((n.r[25] as i32) >> 24) as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0xC), n.r[8] as u8);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 10, 0);
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(8);
                n.r[12] = ((n.r[11] as u32) << 24) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as i32) >> 24) as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xD), n.r[24] as u8);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 16, 0);
                n.r[25] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(6);
                n.r[14] = ((n.r[13] as u32) << 24) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as i32) >> 24) as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0xE), n.r[11] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0xF), 0u64 as u8);
                cur_pc = 0x80280684;
            }
            0x80280684 => {
                cyc += 4;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280690; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280690(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280690 => {
                cyc += 30;
                n.fpu_s(13, 18, 4, 0);
                n.r[9] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.fpu_mfc1(18);
                n.r[12] = ((n.r[10] as u32) << 24) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as i32) >> 24) as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xC), n.r[25] as u8);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 10, 0);
                n.r[11] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(8);
                n.r[14] = ((n.r[13] as u32) << 24) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as i32) >> 24) as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xD), n.r[10] as u8);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 16, 0);
                n.r[12] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(6);
                n.r[8] = ((n.r[24] as u32) << 24) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as i32) >> 24) as i64 as u64;
                cur_pc = 0x80280704;
            }
            0x80280704 => {
                cyc += 4;
                n.w8((n.r[11] as u32).wrapping_add(0xE), n.r[13] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                cur_pc = 0x80280710;
            }
            0x80280710 => {
                cyc += 7;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xF), 0u64 as u8);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028072c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028072C => {
                cyc += 33;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.w16(n.r[4] as u32, n.r[5] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x2), n.r[6] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x4), n.r[7] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x10), n.r[5] as u16);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x14), n.r[7] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x12), n.r[14] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x22), n.r[6] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x24), n.r[7] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x20), n.r[15] as u16);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x34), n.r[7] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x40), n.r[5] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x42), n.r[6] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x50), n.r[5] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x44), n.r[8] as u16);
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x54), n.r[10] as u16);
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                cur_pc = 0x802807AC;
            }
            0x802807AC => {
                cyc += 11;
                n.w16((n.r[4] as u32).wrapping_add(0x62), n.r[6] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x60), n.r[11] as u16);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x64), n.r[12] as u16);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x70), n.r[13] as u16);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x72), n.r[14] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[4] as u32).wrapping_add(0x74), n.r[15] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802807d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802807D8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1C8C), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x1C90), 0u64 as u8);
                cur_pc = 0x802807FC;
            }
            0x802807FC => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3B6C)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x80280834;
                } else {
                    cur_pc = 0x80280828;
                }
            }
            0x80280828 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80280848;
                } else {
                    cur_pc = 0x80280834;
                }
            }
            0x80280834 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C90), n.r[10] as u8);
                cur_pc = 0x80280848;
            }
            0x80280848 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80280868;
                } else {
                    cur_pc = 0x80280854;
                }
            }
            0x80280854 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802807FC; return; }
                    cur_pc = 0x802807FC;
                } else {
                    cur_pc = 0x80280868;
                }
            }
            0x80280868 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280F24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80280874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280874 => {
                cyc += 18;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1C8C), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1C88), n.r[9] as u32);
                n.r[4] = n.r16((n.r[25] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802808BCu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            0x802808BC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1C8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280F24; return;
                } else {
                    cur_pc = 0x802808D0;
                }
            }
            0x802808D0 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802808FCu64;
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802808fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802808FC => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[2] as u16);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028092Cu64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x8028092C => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u16);
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028095Cu64;
                n.r[5] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x8028095C => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[2] as u16);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[24] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028098Cu64;
                n.r[5] = n.r16((n.r[24] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028098c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028098C => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u16);
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[10] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802809BCu64;
                n.r[5] = n.r16((n.r[10] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802809bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802809BC => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[2] as u16);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 1) as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 1) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[14] as u16);
                n.r[15] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x231A), n.r[24] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u16);
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2318), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80280A3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280a3c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280A3C => {
                cyc += 19;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x231E), n.r[13] as u16);
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x231C), n.r[15] as u16);
                n.r[5] = n.r16((n.r[11] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80280A88u64;
                n.r[4] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80280A88 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2320), n.r[2] as u16);
                n.r[31] = 0xFFFFFFFF80280AB0u64;
                n.r[5] = 0xFFFu64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80280AB0 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2316), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x80280AD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280ad0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280AD0 => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2290), n.r[9] as u16);
                n.r[15] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x80280B30;
            }
            0x80280B30 => {
                cyc += 9;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x228E), n.r[12] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280B50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280b50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280B50 => {
                cyc += 25;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x228C), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2288), 0u64 as u16);
                n.r[8] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                cur_pc = 0x80280BB0;
            }
            0x80280BB0 => {
                cyc += 9;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280BD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280bd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280BD0 => {
                cyc += 25;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2286), 0u64 as u16);
                n.r[13] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2280), n.r[11] as u16);
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x227E), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                cur_pc = 0x80280C30;
            }
            0x80280C30 => {
                cyc += 9;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280C50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280c50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280C50 => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3B56)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x227C), n.r[11] as u16);
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2278), n.r[15] as u16);
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                cur_pc = 0x80280CB0;
            }
            0x80280CB0 => {
                cyc += 9;
                n.r[9] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280CD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280cd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280CD0 => {
                cyc += 25;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2276), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2270), n.r[12] as u16);
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x226E), n.r[13] as u16);
                n.r[8] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                cur_pc = 0x80280D30;
            }
            0x80280D30 => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280D50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280d50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280D50 => {
                cyc += 25;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3B56)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x226C), n.r[12] as u16);
                n.r[25] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3B55)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80280DB0;
            }
            0x80280DB0 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2268), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x80280DD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280dd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280DD0 => {
                cyc += 25;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2266), n.r[11] as u16);
                n.r[9] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                cur_pc = 0x80280E30;
            }
            0x80280E30 => {
                cyc += 9;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2260), n.r[13] as u16);
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80280E50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280E50 => {
                cyc += 25;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x225E), n.r[11] as u16);
                n.r[12] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x225C), n.r[13] as u16);
                n.r[25] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80280EB0;
            }
            0x80280EB0 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3B55)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280ed0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280ED0 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2258), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2256), n.r[13] as u16);
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280AD0; return;
                } else {
                    cur_pc = 0x80280F04;
                }
            }
            0x80280F04 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x1C8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802808D0; return;
                } else {
                    cur_pc = 0x80280F24;
                }
            }
            0x80280F24 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80280F34 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1C8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281A4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80280F68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280f68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280F68 => {
                cyc += 33;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[15] as u32);
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0x500000u64;
                n.r[9] = n.r[9] | 0x4340u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB6000000u64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80280FE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80280fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80280FE8 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0x204u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBB000000u64;
                n.r[24] = n.r[24] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFC110000u64;
                n.r[11] = n.r[11] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFF2F0000u64;
                n.r[13] = n.r[13] | 0xFFFFu64;
                n.cycles = cyc; n.pc = 0x80281068; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281068(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281068 => {
                cyc += 33;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFD700000u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3B4C)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[13] = n.r[12] | n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.cycles = cyc; n.pc = 0x802810E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802810e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802810E8 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x1C88)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = 0x7080000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281168; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281168 => {
                cyc += 20;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[15] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x17)) as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x16)) as u64;
                n.multu(n.r[11] as u32, n.r[12] as u32);
                n.r[13] = n.lo;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802811C0;
                } else {
                    cur_pc = 0x802811B8;
                }
            }
            0x802811B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[14];
                if b_taken {
                    cur_pc = 0x802811C4;
                } else {
                    cur_pc = 0x802811C0;
                }
            }
            0x802811C0 => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                cur_pc = 0x802811C4;
            }
            0x802811C4 => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3B56)) as u64;
                n.r[15] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[9] = ((n.r[15] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802811F8;
                } else {
                    cur_pc = 0x802811F0;
                }
            }
            0x802811F0 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802811F8;
            }
            0x802811F8 => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281208; return;
                } else {
                    cur_pc = 0x80281200;
                }
            }
            0x80281200 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281244; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281208; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281208(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281208 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[17] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_sub(0x3B56)) as u64;
                n.r[12] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[17] = n.r[12];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[13] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80281240;
                } else {
                    cur_pc = 0x80281238;
                }
            }
            0x80281238 => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80281240;
            }
            0x80281240 => {
                cyc += 2;
                n.r[17] = n.r[13];
                cur_pc = 0x80281244;
            }
            0x80281244 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3B56)) as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[15] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80281278;
                } else {
                    cur_pc = 0x80281270;
                }
            }
            0x80281270 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80281278;
            }
            0x80281278 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281288; return;
                } else {
                    cur_pc = 0x80281280;
                }
            }
            0x80281280 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802812C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281288; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281288(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281288 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x3B56)) as u64;
                n.r[11] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = n.r[11];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[12] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802812C0;
                } else {
                    cur_pc = 0x802812B8;
                }
            }
            0x802812B8 => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802812C0;
            }
            0x802812C0 => {
                cyc += 2;
                n.r[16] = n.r[12];
                cur_pc = 0x802812C4;
            }
            0x802812C4 => {
                cyc += 4;
                n.r[13] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x802812D8;
                } else {
                    cur_pc = 0x802812D4;
                }
            }
            0x802812D4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802812D4); return;
            }
            0x802812D8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802812F0; return;
                } else {
                    cur_pc = 0x802812E4;
                }
            }
            0x802812E4 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802812F0; return;
                } else {
                    cur_pc = 0x802812EC;
                }
            }
            0x802812EC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802812EC); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802812f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802812F0 => {
                cyc += 33;
                n.r[25] = n.r[18] & 0xFFFu64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[14] = n.lo;
                n.r[24] = n.r[14] & 0xFFFu64;
                n.r[15] = n.r[8] | n.r[1];
                n.r[9] = n.r[24] | n.r[15];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3B56)) as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281370; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281370(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281370 => {
                cyc += 33;
                n.r[13] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0x1FFu64;
                n.r[25] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                n.r[8] = n.r[25] | n.r[1];
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0x17)) as u64;
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x16)) as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x802813F0;
            }
            0x802813F0 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = n.r[14] & 0xFFFu64;
                n.r[8] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0xFFFu64;
                n.r[15] = n.r[11] | n.r[8];
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1C8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), 0u32);
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281A28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028141C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028141c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028141C => {
                cyc += 16;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[6] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[25] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF8028145Cu64;
                n.r[7] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE65C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028145c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028145C => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x6CE0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x6CDC)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x86), n.r[25] as u16);
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[14] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.w16((n.r[12] as u32).wrapping_add(0x2), n.r[15] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x6CDC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802814DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802814dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802814DC => {
                cyc += 18;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x231C), n.r[24] as u16);
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281560; return;
                } else {
                    cur_pc = 0x80281524;
                }
            }
            0x80281524 => {
                cyc += 16;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x86)) as i16 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x86), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x80281560; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281560 => {
                cyc += 18;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                cur_pc = 0x802815A4;
            }
            0x802815A4 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802815EC; return;
                } else {
                    cur_pc = 0x802815B0;
                }
            }
            0x802815B0 => {
                cyc += 16;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x86)) as i16 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802815EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802815ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802815EC => {
                cyc += 18;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                cur_pc = 0x80281630;
            }
            0x80281630 => {
                cyc += 3;
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281678; return;
                } else {
                    cur_pc = 0x8028163C;
                }
            }
            0x8028163C => {
                cyc += 16;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x84)) as i16 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x80281678; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281678 => {
                cyc += 18;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1C90)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                cur_pc = 0x802816BC;
            }
            0x802816BC => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281704; return;
                } else {
                    cur_pc = 0x802816C8;
                }
            }
            0x802816C8 => {
                cyc += 16;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC494)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x84)) as i16 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x84), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80281704; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281704(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281704 => {
                cyc += 18;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[15] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x80281748;
            }
            0x80281748 => {
                cyc += 16;
                n.r[13] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2290), n.r[10] as u16);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[24] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281784; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281784 => {
                cyc += 18;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x228C), n.r[12] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                cur_pc = 0x802817C8;
            }
            0x802817C8 => {
                cyc += 16;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2280), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x80281804; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281804(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281804 => {
                cyc += 18;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[15] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80281848;
            }
            0x80281848 => {
                cyc += 16;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x227C), n.r[12] as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281884; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281884 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2270), n.r[10] as u16);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                cur_pc = 0x802818C8;
            }
            0x802818C8 => {
                cyc += 16;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x226C), n.r[12] as u16);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281904; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281904(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281904 => {
                cyc += 18;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDCE0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2260), n.r[10] as u16);
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80281948;
            }
            0x80281948 => {
                cyc += 16;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x4300000u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x225C), n.r[12] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.r[8] = n.r[8] | 0x40u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80281984; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281984(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281984 => {
                cyc += 18;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDD70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[9] = 0xA14u64;
                cur_pc = 0x802819C8;
            }
            0x802819C8 => {
                cyc += 16;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.r[25] = 0x141Eu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                cur_pc = 0x80281A04;
            }
            0x80281A04 => {
                cyc += 9;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x1C8C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028141C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281A28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281a28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281A28 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80281A4C;
            }
            0x80281A4C => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80281A70 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x1B40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x80281A88;
            }
            0x80281A88 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC520)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281C94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281AAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281aac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281AAC => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C80), n.r[10] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x3ADC)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C7E), n.r[15] as u16);
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281B2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281b2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281B2C => {
                cyc += 16;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x3ADA)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC528)) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[6] = 0x40u64;
                n.r[31] = 0xFFFFFFFF80281B6Cu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C7C), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            0x80281B6C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.cycles = cyc; n.pc = 0x80281B70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281b70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281B70 => {
                cyc += 32;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x8), n.r[8] as u16);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                cur_pc = 0x80281BEC;
            }
            0x80281BEC => {
                cyc += 2;
                n.r[12] = n.r16((n.r[25] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281BF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281BF0 => {
                cyc += 27;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[13] as u16);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[14] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0xC), n.r[25] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281B70; return;
                } else {
                    cur_pc = 0x80281C5C;
                }
            }
            0x80281C5C => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C38), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B40), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80281C94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281c94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281C94 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281A88; return;
                } else {
                    cur_pc = 0x80281CA4;
                }
            }
            0x80281CA4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80281CC8;
                } else {
                    cur_pc = 0x80281CB4;
                }
            }
            0x80281CB4 => {
                cyc += 3;
                n.r[4] = 0x546u64;
                n.r[31] = 0xFFFFFFFF80281CC0u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            0x80281CC0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1B3C), n.r[2] as u32);
                cur_pc = 0x80281CC8;
            }
            0x80281CC8 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B38), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B36), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80281CE4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x1B38)) as i16 as i64 as u64;
                cur_pc = 0x80281CEC;
            }
            0x80281CEC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B36), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80281D0C;
                } else {
                    cur_pc = 0x80281D00;
                }
            }
            0x80281D00 => {
                cyc += 4;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B38), n.r[15] as u16);
                cur_pc = 0x80281D0C;
            }
            0x80281D0C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281E34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281D20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281D20 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE380)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x48)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281E14; return;
                } else {
                    cur_pc = 0x80281D48;
                }
            }
            0x80281D48 => {
                cyc += 18;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[7] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[24] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[12];
                n.r[5] = n.r[13];
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF80281D90u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x80281D90 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (40i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281E14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80281DA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281da4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281DA4 => {
                cyc += 18;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0x190u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1B38), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x1u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1B36), n.r[9] as u8);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C38), 0u64 as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xB0u64;
                n.r[31] = 0xFFFFFFFF80281DECu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80281DEC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2328)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80281E14;
                } else {
                    cur_pc = 0x80281DFC;
                }
            }
            0x80281DFC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDCD8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80281E14u64;
                n.r[5] = 0xCFu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80281E14 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80281D20; return;
                } else {
                    cur_pc = 0x80281E34;
                }
            }
            0x80281E34 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80281E44 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x1B40)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281E50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281E50 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802821C0; return;
                } else {
                    cur_pc = 0x80281E5C;
                }
            }
            0x80281E5C => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB6000000u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB7000000u64;
                n.r[24] = 0x205u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1402u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.cycles = cyc; n.pc = 0x80281EDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281edc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281EDC => {
                cyc += 33;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0x500000u64;
                n.r[12] = n.r[12] | 0x4A50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFC120000u64;
                n.r[24] = n.r[24] | 0x1824u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF330000u64;
                n.r[8] = n.r[8] | 0xFFFFu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.r[12] = n.r[12] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281F5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281f5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281F5C => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1B3C)) as i32 as i64 as u64;
                n.r[24] = 0x7080000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281FDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80281fdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80281FDC => {
                cyc += 21;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0x73F0000u64;
                n.r[25] = n.r[25] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028202C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

