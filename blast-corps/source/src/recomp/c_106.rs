// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802BAEAC {
            if v_pc < 0x802BA74C {
                if v_pc < 0x802BA354 {
                    if v_pc < 0x802BA148 {
                        if v_pc >= 0x802BA010 && v_pc <= 0x802BA074 { f_802ba010(n); }
                        else                         if v_pc >= 0x802BA080 && v_pc <= 0x802BA0EC { f_802ba080(n); }
                        else                         if v_pc >= 0x802BA104 && v_pc <= 0x802BA138 { f_802ba104(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BA148 && v_pc <= 0x802BA148 { f_802ba148(n); }
                        else                         if v_pc >= 0x802BA1C8 && v_pc <= 0x802BA268 { f_802ba1c8(n); }
                        else                         if v_pc >= 0x802BA274 && v_pc <= 0x802BA2BC { f_802ba274(n); }
                        else                         if v_pc >= 0x802BA2CC && v_pc <= 0x802BA34C { f_802ba2cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BA520 {
                        if v_pc >= 0x802BA354 && v_pc <= 0x802BA3E8 { f_802ba354(n); }
                        else                         if v_pc >= 0x802BA3F0 && v_pc <= 0x802BA454 { f_802ba3f0(n); }
                        else                         if v_pc >= 0x802BA46C && v_pc <= 0x802BA518 { f_802ba46c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BA520 && v_pc <= 0x802BA554 { f_802ba520(n); }
                        else                         if v_pc >= 0x802BA5A4 && v_pc <= 0x802BA638 { f_802ba5a4(n); }
                        else                         if v_pc >= 0x802BA640 && v_pc <= 0x802BA6AC { f_802ba640(n); }
                        else                         if v_pc >= 0x802BA6B4 && v_pc <= 0x802BA734 { f_802ba6b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BAB2C {
                    if v_pc < 0x802BA8D0 {
                        if v_pc >= 0x802BA74C && v_pc <= 0x802BA75C { f_802ba74c(n); }
                        else                         if v_pc >= 0x802BA78C && v_pc <= 0x802BA820 { f_802ba78c(n); }
                        else                         if v_pc >= 0x802BA824 && v_pc <= 0x802BA8C0 { f_802ba824(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BA8D0 && v_pc <= 0x802BA960 { f_802ba8d0(n); }
                        else                         if v_pc >= 0x802BA978 && v_pc <= 0x802BAA08 { f_802ba978(n); }
                        else                         if v_pc >= 0x802BAA18 && v_pc <= 0x802BAAAC { f_802baa18(n); }
                        else                         if v_pc >= 0x802BAAB0 && v_pc <= 0x802BAB24 { f_802baab0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BACAC {
                        if v_pc >= 0x802BAB2C && v_pc <= 0x802BABC0 { f_802bab2c(n); }
                        else                         if v_pc >= 0x802BABD0 && v_pc <= 0x802BAC30 { f_802babd0(n); }
                        else                         if v_pc >= 0x802BAC40 && v_pc <= 0x802BACA0 { f_802bac40(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BACAC && v_pc <= 0x802BAD14 { f_802bacac(n); }
                        else                         if v_pc >= 0x802BAD24 && v_pc <= 0x802BAD24 { f_802bad24(n); }
                        else                         if v_pc >= 0x802BAD80 && v_pc <= 0x802BAE00 { f_802bad80(n); }
                        else                         if v_pc >= 0x802BAE0C && v_pc <= 0x802BAE8C { f_802bae0c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802BB79C {
                if v_pc < 0x802BB350 {
                    if v_pc < 0x802BB0AC {
                        if v_pc >= 0x802BAEAC && v_pc <= 0x802BAF3C { f_802baeac(n); }
                        else                         if v_pc >= 0x802BAF50 && v_pc <= 0x802BAFE8 { f_802baf50(n); }
                        else                         if v_pc >= 0x802BAFF8 && v_pc <= 0x802BB098 { f_802baff8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BB0AC && v_pc <= 0x802BB14C { f_802bb0ac(n); }
                        else                         if v_pc >= 0x802BB160 && v_pc <= 0x802BB1F8 { f_802bb160(n); }
                        else                         if v_pc >= 0x802BB200 && v_pc <= 0x802BB274 { f_802bb200(n); }
                        else                         if v_pc >= 0x802BB2A4 && v_pc <= 0x802BB348 { f_802bb2a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BB524 {
                        if v_pc >= 0x802BB350 && v_pc <= 0x802BB3E8 { f_802bb350(n); }
                        else                         if v_pc >= 0x802BB3F8 && v_pc <= 0x802BB478 { f_802bb3f8(n); }
                        else                         if v_pc >= 0x802BB480 && v_pc <= 0x802BB510 { f_802bb480(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BB524 && v_pc <= 0x802BB5B4 { f_802bb524(n); }
                        else                         if v_pc >= 0x802BB5C8 && v_pc <= 0x802BB650 { f_802bb5c8(n); }
                        else                         if v_pc >= 0x802BB660 && v_pc <= 0x802BB6F4 { f_802bb660(n); }
                        else                         if v_pc >= 0x802BB6FC && v_pc <= 0x802BB788 { f_802bb6fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BBB8C {
                    if v_pc < 0x802BB964 {
                        if v_pc >= 0x802BB79C && v_pc <= 0x802BB828 { f_802bb79c(n); }
                        else                         if v_pc >= 0x802BB834 && v_pc <= 0x802BB8A8 { f_802bb834(n); }
                        else                         if v_pc >= 0x802BB8B8 && v_pc <= 0x802BB950 { f_802bb8b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BB964 && v_pc <= 0x802BB9E8 { f_802bb964(n); }
                        else                         if v_pc >= 0x802BBA04 && v_pc <= 0x802BBA44 { f_802bba04(n); }
                        else                         if v_pc >= 0x802BBA60 && v_pc <= 0x802BBAE0 { f_802bba60(n); }
                        else                         if v_pc >= 0x802BBAEC && v_pc <= 0x802BBB6C { f_802bbaec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BBDA4 {
                        if v_pc >= 0x802BBB8C && v_pc <= 0x802BBC1C { f_802bbb8c(n); }
                        else                         if v_pc >= 0x802BBC30 && v_pc <= 0x802BBC68 { f_802bbc30(n); }
                        else                         if v_pc >= 0x802BBC7C && v_pc <= 0x802BBC7C { f_802bbc7c(n); }
                        else                         if v_pc >= 0x802BBCFC && v_pc <= 0x802BBD6C { f_802bbcfc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BBDA4 && v_pc <= 0x802BBE2C { f_802bbda4(n); }
                        else                         if v_pc >= 0x802BBE58 && v_pc <= 0x802BBEB8 { f_802bbe58(n); }
                        else                         if v_pc >= 0x802BBEE8 && v_pc <= 0x802BBF80 { f_802bbee8(n); }
                        else                         if v_pc >= 0x802BBF98 && v_pc <= 0x802BBFA8 { f_802bbf98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802BA010 || nxt > 0x802BBFA8 { return; }
    }
}

pub fn f_802ba010(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA010 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x236C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA020u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802BA020 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x236C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA030u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802BA030 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x236C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA040u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802BA040 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x236C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA050u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802BA050 => {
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
            0x802BA074 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x918), 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802BA080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA080 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x8F0), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w32((n.r[1] as u32).wrapping_sub(0x914), 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[3] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w8((n.r[1] as u32).wrapping_sub(0x8EF), 0u64 as u8);
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x5D74)) as i32 as i64 as u64;
                cur_pc = 0x802BA0B8;
            }
            0x802BA0B8 => {
                cyc += 3;
                n.r[4] = n.r16(n.r[3] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802BA0EC;
                } else {
                    cur_pc = 0x802BA0C4;
                }
            }
            0x802BA0C4 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[4];
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BA0B8; return; }
                    cur_pc = 0x802BA0B8;
                } else {
                    cur_pc = 0x802BA0CC;
                }
            }
            0x802BA0CC => {
                cyc += 9;
                n.r[4] = n.r16((n.r[3] as u32).wrapping_sub(0x4)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x918), n.r[4] as u32);
                n.r[4] = n.r16((n.r[3] as u32).wrapping_sub(0x2)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x914), n.r[4] as u32);
                cur_pc = 0x802BA0EC;
            }
            0x802BA0EC => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba104(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA104 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[7] = 0xFFu64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA138u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802BA138 => {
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

pub fn f_802ba148(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA148 => {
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
                n.cycles = cyc; n.pc = 0x802BA1C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba1c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA1C8 => {
                cyc += 21;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA21Cu64;
                n.r[21] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BA21C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[1] = if (n.r[17] as i64) < (16001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x928)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BA248;
                } else {
                    cur_pc = 0x802BA22C;
                }
            }
            0x802BA22C => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA2CC; return;
                } else {
                    cur_pc = 0x802BA234;
                }
            }
            0x802BA234 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA23Cu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802BA23C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x928), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA2CC; return;
                } else {
                    cur_pc = 0x802BA248;
                }
            }
            0x802BA248 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA268;
                } else {
                    cur_pc = 0x802BA250;
                }
            }
            0x802BA250 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x75u64;
                n.r[31] = 0xFFFFFFFF802BA268u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF6D8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802BA268 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFF060)) as i32 as i64 as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA278; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BA274; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba274(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA274 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802BA278;
            }
            0x802BA278 => {
                cyc += 7;
                n.r[6] = 0x7FFFu64;
                n.r[17] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x928)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA294u64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x802BA294 => {
                cyc += 5;
                n.r[21] = ((n.r[21] as i32) >> 5) as i64 as u64;
                n.r[6] = 0x40u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) < 0;
                n.r[1] = if (n.r[6] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802BA2B8;
                } else {
                    cur_pc = 0x802BA2A8;
                }
            }
            0x802BA2A8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA2BC;
                } else {
                    cur_pc = 0x802BA2B0;
                }
            }
            0x802BA2B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = 0x7Fu64;
                if b_taken {
                    cur_pc = 0x802BA2BC;
                } else {
                    cur_pc = 0x802BA2B8;
                }
            }
            0x802BA2B8 => {
                cyc += 2;
                n.r[6] = 0u64;
                cur_pc = 0x802BA2BC;
            }
            0x802BA2BC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x928)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA2CCu64;
                n.r[5] = 0x4u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba2cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA2CC => {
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
                cur_pc = 0x802BA34C;
            }
            0x802BA34C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba354(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA354 => {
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
                cur_pc = 0x802BA384;
            }
            0x802BA384 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF802BA3A4u64;
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.cycles = cyc; n.pc = 0x802BA104; return;
            }
            0x802BA3A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA3ACu64;
                n.cycles = cyc; n.pc = 0x802BA5A4; return;
            }
            0x802BA3AC => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFF630)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA3E8;
                } else {
                    cur_pc = 0x802BA3C0;
                }
            }
            0x802BA3C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA3C8u64;
                n.cycles = cyc; n.pc = 0x802BA6AC; return;
            }
            0x802BA3C8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D6)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA4A8; return;
                } else {
                    cur_pc = 0x802BA3D8;
                }
            }
            0x802BA3D8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7430)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA4A8; return;
                } else {
                    cur_pc = 0x802BA3E8;
                }
            }
            0x802BA3E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA3F0u64;
                n.cycles = cyc; n.pc = 0x802BA638; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba3f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA3F0 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF6FC)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[15] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BA424;
                } else {
                    cur_pc = 0x802BA410;
                }
            }
            0x802BA410 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BA424;
                } else {
                    cur_pc = 0x802BA420;
                }
            }
            0x802BA420 => {
                cyc += 2;
                n.r[8] = n.r[15];
                cur_pc = 0x802BA424;
            }
            0x802BA424 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA42Cu64;
                n.w16(n.r[14] as u32, n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x802BAD24; return;
            }
            0x802BA42C => {
                cyc += 5;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA440u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802BA440 => {
                cyc += 5;
                n.r[1] = 0x45160000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BA454u64;
                n.r[15] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802BA454 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA46Cu64;
                n.r[12] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba46c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA46C => {
                cyc += 15;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[25] = 0x960u64;
                n.r[30] = 0x320u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA4A8u64;
                n.r[24] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802BA4A8 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BA4EC;
                } else {
                    cur_pc = 0x802BA4D0;
                }
            }
            0x802BA4D0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802BA4E4u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BA4E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BA500;
                } else {
                    cur_pc = 0x802BA4EC;
                }
            }
            0x802BA4EC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802BA500u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BA500 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA508u64;
                n.cycles = cyc; n.pc = 0x802BABEC; return;
            }
            0x802BA508 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA520; return;
                } else {
                    cur_pc = 0x802BA518;
                }
            }
            0x802BA518 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA520u64;
                n.cycles = cyc; n.pc = 0x802BA9A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba520(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA520 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BA528u64;
                n.cycles = cyc; n.pc = 0x802BA91C; return;
            }
            0x802BA528 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BA554u64;
                n.r[5] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802BA554 => {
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

pub fn f_802ba5a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA5A4 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF6F4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6F8)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BA5E8u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BA5E8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x918)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA608;
                } else {
                    cur_pc = 0x802BA5FC;
                }
            }
            0x802BA5FC => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x8F0), n.r[11] as u8);
                cur_pc = 0x802BA608;
            }
            0x802BA608 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x914)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA628;
                } else {
                    cur_pc = 0x802BA61C;
                }
            }
            0x802BA61C => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x8EF), n.r[11] as u8);
                cur_pc = 0x802BA628;
            }
            0x802BA628 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BA638 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BA640; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA640 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[7] = 0xFFFFFFFF802F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5D62)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 5) as i64 as u64;
                cur_pc = 0x802BA660;
            }
            0x802BA660 => {
                cyc += 3;
                n.r[5] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[5] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802BA690;
                } else {
                    cur_pc = 0x802BA66C;
                }
            }
            0x802BA66C => {
                cyc += 3;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[6] != n.r[7];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BA660; return; }
                    cur_pc = 0x802BA660;
                } else {
                    cur_pc = 0x802BA678;
                }
            }
            0x802BA678 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BA660; return; }
                    cur_pc = 0x802BA660;
                } else {
                    cur_pc = 0x802BA684;
                }
            }
            0x802BA684 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x3)) as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BA660; return; }
                    cur_pc = 0x802BA660;
                } else {
                    cur_pc = 0x802BA690;
                }
            }
            0x802BA690 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802BA69C;
                } else {
                    cur_pc = 0x802BA698;
                }
            }
            0x802BA698 => {
                cyc += 2;
                n.w16((n.r[1] as u32).wrapping_sub(0x904), n.r[4] as u16);
                cur_pc = 0x802BA69C;
            }
            0x802BA69C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BA6AC => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.cycles = cyc; n.pc = 0x802BA6B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba6b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA6B4 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x92A)) as i16 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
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
                cur_pc = 0x802BA72C;
            }
            0x802BA72C => {
                cyc += 3;
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                cur_pc = 0x802BA734;
            }
            0x802BA734 => {
                cyc += 6;
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                let b_taken = n.r[4] == n.r[8];
                n.w16((n.r[1] as u32).wrapping_sub(0x92A), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA78C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BA74C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba74c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA74C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x928)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA78C; return;
                } else {
                    cur_pc = 0x802BA75C;
                }
            }
            0x802BA75C => {
                cyc += 12;
                n.fpu_mtc1(0, n.r[8] as u32);
                n.r[1] = 0x3FC00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_w(32, 0, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26E0));
                n.r[5] = 0x10u64;
                n.fpu_s(2, 6, 0, 2);
                n.fpu_s(0, 4, 4, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802BA78Cu64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba78c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA78C => {
                cyc += 33;
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[20] = 0xFFFFFFFF80360000u64;
                n.r[20] = n.r16((n.r[20] as u32).wrapping_add(0x4452)) as u64;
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
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                cur_pc = 0x802BA80C;
            }
            0x802BA80C => {
                cyc += 5;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (4096i64) { 1 } else { 0 };
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                let b_taken = n.r[1] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA824; return;
                } else {
                    cur_pc = 0x802BA820;
                }
            }
            0x802BA820 => {
                cyc += 2;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BA824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA824 => {
                cyc += 4;
                n.r[21] = 0x555u64;
                n.divu(n.r[20] as u32, n.r[21] as u32);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802BA838;
                } else {
                    cur_pc = 0x802BA834;
                }
            }
            0x802BA834 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BA834); return;
            }
            0x802BA838 => {
                cyc += 9;
                n.r[21] = n.hi;
                n.fpu_mtc1(0, n.r[21] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26DC));
                n.fpu_w(32, 0, 0);
                n.r[20] = n.lo;
                n.r[20] = n.lo;
                let b_taken = n.r[20] == 0u64;
                n.fpu_s(3, 0, 0, 2);
                if b_taken {
                    cur_pc = 0x802BA888;
                } else {
                    cur_pc = 0x802BA85C;
                }
            }
            0x802BA85C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BA8A8;
                } else {
                    cur_pc = 0x802BA868;
                }
            }
            0x802BA868 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BA880u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802BA880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BA8C0;
                } else {
                    cur_pc = 0x802BA888;
                }
            }
            0x802BA888 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BA8A0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802BA8A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BA8C0;
                } else {
                    cur_pc = 0x802BA8A8;
                }
            }
            0x802BA8A8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BA8C0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802BA8C0 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF802F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA8D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BA8D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba8d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA8D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[21] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802BA8DC;
                } else {
                    cur_pc = 0x802BA8D8;
                }
            }
            0x802BA8D8 => {
                cyc += 2;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802BA8DC;
            }
            0x802BA8DC => {
                cyc += 12;
                n.fpu_mtc1(0, n.r[21] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26D8));
                n.fpu_w(32, 0, 0);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[21] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802BA90Cu64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BA90C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BA91C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF6F4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6F8)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BA960u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802BA960 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6F0)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BA990; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BA978; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ba978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BA978 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x43DA)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[12] as u8);
                cur_pc = 0x802BA990;
            }
            0x802BA990 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BA9A0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43D6)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAAF8; return;
                } else {
                    cur_pc = 0x802BA9BC;
                }
            }
            0x802BA9BC => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D60)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAA00u64;
                n.r[24] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802BAA00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BAA08u64;
                n.r[24] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802BAA08 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7426)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAAE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BAA18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802baa18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAA18 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x8F0)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BAA38;
                } else {
                    cur_pc = 0x802BAA30;
                }
            }
            0x802BAA30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BAA38u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802BAA38 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x8EF)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BAA64;
                } else {
                    cur_pc = 0x802BAA48;
                }
            }
            0x802BAA48 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802BAA64u64;
                n.r[24] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802BAA64 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAAE0; return;
                } else {
                    cur_pc = 0x802BAA74;
                }
            }
            0x802BAA74 => {
                cyc += 5;
                n.r[8] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BAA8C;
                } else {
                    cur_pc = 0x802BAA88;
                }
            }
            0x802BAA88 => {
                cyc += 2;
                n.r[9] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BAA8C;
            }
            0x802BAA8C => {
                cyc += 3;
                n.r[1] = if (n.r[9] as i64) < (10001i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAAE0; return;
                } else {
                    cur_pc = 0x802BAA98;
                }
            }
            0x802BAA98 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[23] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAAB0; return;
                } else {
                    cur_pc = 0x802BAAAC;
                }
            }
            0x802BAAAC => {
                cyc += 2;
                n.r[9] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BAAB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802baab0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAAB0 => {
                cyc += 3;
                n.r[1] = if (n.r[9] as i64) < (10001i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BAAE0;
                } else {
                    cur_pc = 0x802BAABC;
                }
            }
            0x802BAABC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[23] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BAAD4;
                } else {
                    cur_pc = 0x802BAAD0;
                }
            }
            0x802BAAD0 => {
                cyc += 2;
                n.r[9] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BAAD4;
            }
            0x802BAAD4 => {
                cyc += 3;
                n.r[1] = if (n.r[9] as i64) < (10001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABDC; return;
                } else {
                    cur_pc = 0x802BAAE0;
                }
            }
            0x802BAAE0 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43D9)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[9] as u8);
                cur_pc = 0x802BAAF8;
            }
            0x802BAAF8 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x43D8)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAB34; return;
                } else {
                    cur_pc = 0x802BAB08;
                }
            }
            0x802BAB08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BAB10u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80278318; return;
            }
            0x802BAB0C => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                cur_pc = 0x802BAB10;
            }
            0x802BAB10 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAB24u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802BAB24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BAB2Cu64;
                n.cycles = cyc; n.pc = 0x802A5E60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bab2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAB2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BAB34u64;
                n.cycles = cyc; n.pc = 0x802C049C; return;
            }
            0x802BAB34 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x902)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABD0; return;
                } else {
                    cur_pc = 0x802BAB44;
                }
            }
            0x802BAB44 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x901)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABDC; return;
                } else {
                    cur_pc = 0x802BAB54;
                }
            }
            0x802BAB54 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x8FF)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802BABA0;
                } else {
                    cur_pc = 0x802BAB64;
                }
            }
            0x802BAB64 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x70000u64;
                n.r[9] = n.r[9] | 0xA120u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3B44)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFFu64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAB90u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802BAB90 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x8FF), n.r[5] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABDC; return;
                } else {
                    cur_pc = 0x802BABA0;
                }
            }
            0x802BABA0 => {
                cyc += 8;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x900)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x900), n.r[5] as u8);
                n.r[1] = 0x12u64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABDC; return;
                } else {
                    cur_pc = 0x802BABC0;
                }
            }
            0x802BABC0 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x901), n.r[5] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BABDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BABD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802babd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BABD0 => {
                cyc += 4;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x902), n.r[5] as u8);
                cur_pc = 0x802BABDC;
            }
            0x802BABDC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BABEC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BAC30;
                } else {
                    cur_pc = 0x802BAC1C;
                }
            }
            0x802BAC1C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BAC40; return;
                } else {
                    cur_pc = 0x802BAC30;
                }
            }
            0x802BAC30 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BAC40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bac40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAC40 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802BAC7Cu64;
                n.r[23] = 0x59D8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802BAC7C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BACA0;
                } else {
                    cur_pc = 0x802BAC90;
                }
            }
            0x802BAC90 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF704)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BACAC; return;
                } else {
                    cur_pc = 0x802BACA0;
                }
            }
            0x802BACA0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF708)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BACAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bacac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BACAC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BACF4u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802BACF4 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF70C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAD14u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802BAD14 => {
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

pub fn f_802bad24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAD24 => {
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
                n.r[3] = 0xAu64;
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

pub fn f_802bad80(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAD80 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802BAE00u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802BAE00 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BAE0Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFA20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bae0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAE0C => {
                cyc += 33;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802BAE8C;
            }
            0x802BAE8C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAEACu64;
                n.r[24] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802baeac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAEAC => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802BAEE8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802BAEE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAEFCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BAEFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAF10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BAF10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAF24u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802BAF24 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAF3Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802BAF3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAF50u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802baf50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAF50 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802BAF64u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BAF64 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAF74u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802BAF74 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BAF88u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802BAF88 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802BAF9Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BAF9C => {
                cyc += 13;
                n.r[9] = 0x0u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA2), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x6u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAFD0u64;
                n.r[11] = 0x1B58u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802BAFD0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x6u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802BAFE8u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802BAFE8 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BAFF8u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802BB274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802baff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BAFF8 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB030u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802BB030 => {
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
            0x802BB054 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0x1770u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x2328u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFA20)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB098u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB098 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB0ACu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb0ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB0AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB0C0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802BB0C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB0D4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB0D4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB0E8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB0E8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB0FCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802BB0FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB110u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802BB110 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB124u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB124 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB138u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB138 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB14Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802BB14C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB160u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb160(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB160 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BB170 => {
                cyc += 4;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFA20)) as i32 as i64 as u64;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                cur_pc = 0x802BB17C;
            }
            0x802BB17C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[3] == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802BB190;
                } else {
                    cur_pc = 0x802BB18C;
                }
            }
            0x802BB18C => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802BB190;
            }
            0x802BB190 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BB1A0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFA20)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x51C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x518)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB1D0u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802BB1D0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x524)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB1E8;
                } else {
                    cur_pc = 0x802BB1E0;
                }
            }
            0x802BB1E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB1E8u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802BB1E8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x528)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB200; return;
                } else {
                    cur_pc = 0x802BB1F8;
                }
            }
            0x802BB1F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB200u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB200 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x520)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB218;
                } else {
                    cur_pc = 0x802BB210;
                }
            }
            0x802BB210 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB218u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802BB218 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BB230 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[7] = 0x6u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB264u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802BB264 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BB274 => {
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
                n.cycles = cyc; n.pc = 0x802BB2A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb2a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB2A4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802BB2CCu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFA20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BB230; return;
            }
            0x802BB2CC => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB2E0;
                } else {
                    cur_pc = 0x802BB2D8;
                }
            }
            0x802BB2D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB2E0u64;
                n.cycles = cyc; n.pc = 0x802BB4C0; return;
            }
            0x802BB2E0 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[24] = 0x6u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB30Cu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A92C8; return;
            }
            0x802BB30C => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB350; return;
                } else {
                    cur_pc = 0x802BB334;
                }
            }
            0x802BB334 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802BB348u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BB348 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB364; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB350; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb350(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB350 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802BB364u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BB364 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB36Cu64;
                n.cycles = cyc; n.pc = 0x802BB8B8; return;
            }
            0x802BB36C => {
                cyc += 18;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), 0u64 as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5DF0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = 0x0u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BB3B4u64;
                n.r[24] = 0x6u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802BB3B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB3BCu64;
                n.r[24] = 0x6u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802BB3BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB3C4u64;
                n.cycles = cyc; n.pc = 0x8029C5EC; return;
            }
            0x802BB3C4 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802BB3E0u64;
                n.r[24] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802BB3E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB3E8u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802BB3E8 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB400; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB3F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb3f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB3F8 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[8] as u8);
                cur_pc = 0x802BB400;
            }
            0x802BB400 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[4] as u32);
                n.w16(n.r[6] as u32, 0u64 as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443E)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.fpu_ldc1(20, n.r[29] as u32);
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x8));
                cur_pc = 0x802BB478;
            }
            0x802BB478 => {
                cyc += 3;
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802BB480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb480(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB480 => {
                cyc += 16;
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
            0x802BB4C0 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                cur_pc = 0x802BB4C4;
            }
            0x802BB4C4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB530; return;
                } else {
                    cur_pc = 0x802BB4D4;
                }
            }
            0x802BB4D4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB4E8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB4E8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB4FCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB4FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB510u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB510 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB524u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb524(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB524 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB818; return;
                } else {
                    cur_pc = 0x802BB530;
                }
            }
            0x802BB530 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB594;
                } else {
                    cur_pc = 0x802BB540;
                }
            }
            0x802BB540 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB550u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802BB550 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26D0));
                n.fpu_s(62, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802BB594;
                } else {
                    cur_pc = 0x802BB564;
                }
            }
            0x802BB564 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB578u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB578 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB58Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB58C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB62C; return;
                } else {
                    cur_pc = 0x802BB594;
                }
            }
            0x802BB594 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1D)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB5F8; return;
                } else {
                    cur_pc = 0x802BB5A4;
                }
            }
            0x802BB5A4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB5B4u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802BB5B4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26CC));
                n.fpu_s(60, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB5F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB5C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb5c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB5C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB5DCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB5DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB5F0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB5F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BB62C;
                } else {
                    cur_pc = 0x802BB5F8;
                }
            }
            0x802BB5F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802BB60Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB60C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x528)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB650;
                } else {
                    cur_pc = 0x802BB61C;
                }
            }
            0x802BB61C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB624u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802BB624 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BB650;
                } else {
                    cur_pc = 0x802BB62C;
                }
            }
            0x802BB62C => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFAD8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB650;
                } else {
                    cur_pc = 0x802BB640;
                }
            }
            0x802BB640 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB650u64;
                n.r[5] = 0x6Fu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802BB650 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC15)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB690; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB660; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb660(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB660 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB674u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB674 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB688u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB688 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB704; return;
                } else {
                    cur_pc = 0x802BB690;
                }
            }
            0x802BB690 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC16)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB6D0;
                } else {
                    cur_pc = 0x802BB6A0;
                }
            }
            0x802BB6A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB6B4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB6B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB6C8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB6C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB704; return;
                } else {
                    cur_pc = 0x802BB6D0;
                }
            }
            0x802BB6D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802BB6E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BB6E4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x524)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB728; return;
                } else {
                    cur_pc = 0x802BB6F4;
                }
            }
            0x802BB6F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB6FCu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb6fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB6FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BB728;
                } else {
                    cur_pc = 0x802BB704;
                }
            }
            0x802BB704 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFADC)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB728;
                } else {
                    cur_pc = 0x802BB718;
                }
            }
            0x802BB718 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB728u64;
                n.r[5] = 0x6Eu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802BB728 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB730u64;
                n.cycles = cyc; n.pc = 0x802BB868; return;
            }
            0x802BB730 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB7A8; return;
                } else {
                    cur_pc = 0x802BB738;
                }
            }
            0x802BB738 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB748u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802BB748 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0x42C80000u64;
                if b_taken {
                    cur_pc = 0x802BB774;
                } else {
                    cur_pc = 0x802BB754;
                }
            }
            0x802BB754 => {
                cyc += 8;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x64u64;
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[9] = n.fpu_mfc1(0);
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB818; return;
                } else {
                    cur_pc = 0x802BB774;
                }
            }
            0x802BB774 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB788u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BB788 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB79Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb79c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB79C => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802BB818;
                } else {
                    cur_pc = 0x802BB7A8;
                }
            }
            0x802BB7A8 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB818;
                } else {
                    cur_pc = 0x802BB7B4;
                }
            }
            0x802BB7B4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB7D4;
                } else {
                    cur_pc = 0x802BB7C4;
                }
            }
            0x802BB7C4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB818;
                } else {
                    cur_pc = 0x802BB7D4;
                }
            }
            0x802BB7D4 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFAE0)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802BB7F8;
                } else {
                    cur_pc = 0x802BB7E8;
                }
            }
            0x802BB7E8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB7F8u64;
                n.r[5] = 0x6Du64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802BB7F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802BB80Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802BB80C => {
                cyc += 3;
                n.r[3] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB854; return;
                } else {
                    cur_pc = 0x802BB818;
                }
            }
            0x802BB818 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB828u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802BB828 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB854; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB834; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB834 => {
                cyc += 6;
                n.r[3] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[3] as u8);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x520)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB854;
                } else {
                    cur_pc = 0x802BB84C;
                }
            }
            0x802BB84C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB854u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802BB854 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BB868 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF802F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                cur_pc = 0x802BB870;
            }
            0x802BB870 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x11u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[3] != n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802BB8A8;
                } else {
                    cur_pc = 0x802BB884;
                }
            }
            0x802BB884 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BB88Cu64;
                n.cycles = cyc; n.pc = 0x8029C6E4; return;
            }
            0x802BB88C => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    cur_pc = 0x802BB8A8;
                } else {
                    cur_pc = 0x802BB894;
                }
            }
            0x802BB894 => {
                cyc += 4;
                n.r[8] = n.r[16];
                n.r[10] = n.r[17];
                n.r[31] = 0xFFFFFFFF802BB8A4u64;
                n.r[9] = n.r[18];
                n.cycles = cyc; n.pc = 0x802AC0BC; return;
            }
            0x802BB8A4 => {
                cyc += 2;
                n.r[2] = n.r[5];
                cur_pc = 0x802BB8A8;
            }
            0x802BB8A8 => {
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

pub fn f_802bb8b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB8B8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BB8FC;
                } else {
                    cur_pc = 0x802BB8E8;
                }
            }
            0x802BB8E8 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BB90C;
                } else {
                    cur_pc = 0x802BB8FC;
                }
            }
            0x802BB8FC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BB90C;
            }
            0x802BB90C => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802BB950u64;
                n.r[23] = 0x1B58u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802BB950 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BB974; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BB964; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bb964(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BB964 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFAE4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BB980;
                } else {
                    cur_pc = 0x802BB974;
                }
            }
            0x802BB974 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFAE8)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BB980;
            }
            0x802BB980 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFACC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x6u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB9C8u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802BB9C8 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BB9E8u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802BB9E8 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBA04u64;
                n.r[11] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802AABE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bba04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBA04 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFAD4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAC8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFAD0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0x6u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF720)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBA44u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D040; return;
            }
            0x802BBA44 => {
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

pub fn f_802bba60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBA60 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802BBAE0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802BBAE0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BBAECu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFDF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbaec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBAEC => {
                cyc += 33;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802BBB6C;
            }
            0x802BBB6C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBB8Cu64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbb8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBB8C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802BBBC8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802BBBC8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBBDCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802BBBDC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBBF0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802BBBF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBC04u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802BBC04 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBC1Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802BBC1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBC30u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbc30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBC30 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802BBC44u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802BBC44 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBC54u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802BBC54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BBC68u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802BBC68 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFAF0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802BBC7Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbc7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBC7C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x137), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BBCFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbcfc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBCFC => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x136), 0u64 as u8);
                n.r[8] = 0xF0000u64;
                n.r[8] = n.r[8] | 0x423Fu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x140), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13C), n.r[8] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBD44u64;
                n.r[11] = 0x3A98u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802BBD44 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x7u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802BBD5Cu64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802BBD5C => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBD6Cu64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802BBEB8; return;
            }
            0x802BBD6C => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFEA4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFEAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBDA4u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbda4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBDA4 => {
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
            0x802BBDC8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFDF0)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802BBE00u64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802BBE00 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BBE10 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BBE2C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFDF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x158)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x154)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBE58u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbe58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBE58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BBE60u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802BBE60 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BBE74 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFE9C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[7] = 0x7u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBEA8u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802BBEA8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BBEB8 => {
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
                n.cycles = cyc; n.pc = 0x802BBEE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbee8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBEE8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF802BBF08u64;
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.cycles = cyc; n.pc = 0x802BBE74; return;
            }
            0x802BBF08 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFDF0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802BBF24;
                } else {
                    cur_pc = 0x802BBF1C;
                }
            }
            0x802BBF1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BBF24u64;
                n.cycles = cyc; n.pc = 0x802BC2C8; return;
            }
            0x802BBF24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BBF2Cu64;
                n.cycles = cyc; n.pc = 0x802BC578; return;
            }
            0x802BBF2C => {
                cyc += 6;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBF44u64;
                n.r[18] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802BBF44 => {
                cyc += 7;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2328u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBF60u64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802BBF60 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBF6Cu64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802BBF6C => {
                cyc += 5;
                n.r[1] = 0x43200000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BBF80u64;
                n.r[15] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802BBF80 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BBF98u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bbf98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BBF98 => {
                cyc += 4;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r8((n.r[18] as u32).wrapping_sub(0x138)) as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BC02C; return;
                } else {
                    cur_pc = 0x802BBFA8;
                }
            }
            0x802BBFA8 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x14C)) as i32 as i64 as u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[30] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r32((n.r[18] as u32).wrapping_sub(0x160)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[30] as u32).wrapping_sub(0x144)) as i32 as i64 as u64;
                n.r[1] = 0x42C80000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[18] as u32);
                n.fpu_mtc1(2, n.r[30] as u32);
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.fpu_w(32, 0, 0);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x148)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_s(2, 2, 2, 0);
                n.fpu_s(36, 2, 2, 0);
                n.r[18] = n.fpu_mfc1(2);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r32((n.r[18] as u32).wrapping_sub(0x150)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[25] as u32);
                n.fpu_w(32, 4, 4);
                n.fpu_s(2, 4, 4, 0);
                n.fpu_s(36, 4, 4, 0);
                n.r[25] = n.fpu_mfc1(4);
                n.r[8] = ((n.r[18] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BC028; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

