// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80264F7C {
            if v_pc < 0x802647F0 {
                if v_pc < 0x80264418 {
                    if v_pc < 0x802641D4 {
                        if v_pc >= 0x8026402C && v_pc <= 0x80264098 { f_8026402c(n); }
                        else                         if v_pc >= 0x802640AC && v_pc <= 0x80264134 { f_802640ac(n); }
                        else                         if v_pc >= 0x80264144 && v_pc <= 0x802641CC { f_80264144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802641D4 && v_pc <= 0x80264254 { f_802641d4(n); }
                        else                         if v_pc >= 0x80264264 && v_pc <= 0x802642B0 { f_80264264(n); }
                        else                         if v_pc >= 0x802642CC && v_pc <= 0x80264350 { f_802642cc(n); }
                        else                         if v_pc >= 0x80264374 && v_pc <= 0x80264408 { f_80264374(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802645F0 {
                        if v_pc >= 0x80264418 && v_pc <= 0x80264494 { f_80264418(n); }
                        else                         if v_pc >= 0x802644AC && v_pc <= 0x80264544 { f_802644ac(n); }
                        else                         if v_pc >= 0x8026455C && v_pc <= 0x80264570 { f_8026455c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802645F0 && v_pc <= 0x802645F0 { f_802645f0(n); }
                        else                         if v_pc >= 0x80264670 && v_pc <= 0x8026469C { f_80264670(n); }
                        else                         if v_pc >= 0x802646F0 && v_pc <= 0x8026471C { f_802646f0(n); }
                        else                         if v_pc >= 0x80264770 && v_pc <= 0x8026479C { f_80264770(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80264B24 {
                    if v_pc < 0x80264958 {
                        if v_pc >= 0x802647F0 && v_pc <= 0x8026488C { f_802647f0(n); }
                        else                         if v_pc >= 0x80264894 && v_pc <= 0x802648FC { f_80264894(n); }
                        else                         if v_pc >= 0x80264900 && v_pc <= 0x80264954 { f_80264900(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80264958 && v_pc <= 0x80264958 { f_80264958(n); }
                        else                         if v_pc >= 0x802649CC && v_pc <= 0x80264A1C { f_802649cc(n); }
                        else                         if v_pc >= 0x80264A34 && v_pc <= 0x80264A34 { f_80264a34(n); }
                        else                         if v_pc >= 0x80264AB4 && v_pc <= 0x80264B18 { f_80264ab4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80264DAC {
                        if v_pc >= 0x80264B24 && v_pc <= 0x80264BB4 { f_80264b24(n); }
                        else                         if v_pc >= 0x80264BB8 && v_pc <= 0x80264C30 { f_80264bb8(n); }
                        else                         if v_pc >= 0x80264C60 && v_pc <= 0x80264D00 { f_80264c60(n); }
                        else                         if v_pc >= 0x80264D08 && v_pc <= 0x80264DA0 { f_80264d08(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80264DAC && v_pc <= 0x80264DD4 { f_80264dac(n); }
                        else                         if v_pc >= 0x80264DE0 && v_pc <= 0x80264E60 { f_80264de0(n); }
                        else                         if v_pc >= 0x80264E74 && v_pc <= 0x80264EF8 { f_80264e74(n); }
                        else                         if v_pc >= 0x80264F00 && v_pc <= 0x80264F44 { f_80264f00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80265798 {
                if v_pc < 0x8026532C {
                    if v_pc < 0x8026510C {
                        if v_pc >= 0x80264F7C && v_pc <= 0x80264F7C { f_80264f7c(n); }
                        else                         if v_pc >= 0x80264FE8 && v_pc <= 0x80264FE8 { f_80264fe8(n); }
                        else                         if v_pc >= 0x80265068 && v_pc <= 0x802650FC { f_80265068(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026510C && v_pc <= 0x802651A0 { f_8026510c(n); }
                        else                         if v_pc >= 0x802651AC && v_pc <= 0x80265200 { f_802651ac(n); }
                        else                         if v_pc >= 0x80265230 && v_pc <= 0x8026528C { f_80265230(n); }
                        else                         if v_pc >= 0x802652B0 && v_pc <= 0x802652B0 { f_802652b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80265584 {
                        if v_pc >= 0x8026532C && v_pc <= 0x802653A8 { f_8026532c(n); }
                        else                         if v_pc >= 0x802653D8 && v_pc <= 0x80265474 { f_802653d8(n); }
                        else                         if v_pc >= 0x8026547C && v_pc <= 0x802654F8 { f_8026547c(n); }
                        else                         if v_pc >= 0x80265508 && v_pc <= 0x8026557C { f_80265508(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80265584 && v_pc <= 0x802655FC { f_80265584(n); }
                        else                         if v_pc >= 0x80265600 && v_pc <= 0x80265674 { f_80265600(n); }
                        else                         if v_pc >= 0x8026567C && v_pc <= 0x802656E8 { f_8026567c(n); }
                        else                         if v_pc >= 0x80265718 && v_pc <= 0x80265784 { f_80265718(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80265B7C {
                    if v_pc < 0x80265924 {
                        if v_pc >= 0x80265798 && v_pc <= 0x8026582C { f_80265798(n); }
                        else                         if v_pc >= 0x80265834 && v_pc <= 0x80265864 { f_80265834(n); }
                        else                         if v_pc >= 0x80265884 && v_pc <= 0x80265914 { f_80265884(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80265924 && v_pc <= 0x80265990 { f_80265924(n); }
                        else                         if v_pc >= 0x802659B4 && v_pc <= 0x80265A0C { f_802659b4(n); }
                        else                         if v_pc >= 0x80265A44 && v_pc <= 0x80265ACC { f_80265a44(n); }
                        else                         if v_pc >= 0x80265AD4 && v_pc <= 0x80265B74 { f_80265ad4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80265DB8 {
                        if v_pc >= 0x80265B7C && v_pc <= 0x80265BD0 { f_80265b7c(n); }
                        else                         if v_pc >= 0x80265C10 && v_pc <= 0x80265C88 { f_80265c10(n); }
                        else                         if v_pc >= 0x80265CB4 && v_pc <= 0x80265D20 { f_80265cb4(n); }
                        else                         if v_pc >= 0x80265D28 && v_pc <= 0x80265DB0 { f_80265d28(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80265DB8 && v_pc <= 0x80265E38 { f_80265db8(n); }
                        else                         if v_pc >= 0x80265E48 && v_pc <= 0x80265EB8 { f_80265e48(n); }
                        else                         if v_pc >= 0x80265EE8 && v_pc <= 0x80265F7C { f_80265ee8(n); }
                        else                         if v_pc >= 0x80265F80 && v_pc <= 0x80265FF4 { f_80265f80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8026402C || nxt > 0x80265FF4 { return; }
    }
}

pub fn f_8026402c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026402C => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80264070;
                } else {
                    cur_pc = 0x8026403C;
                }
            }
            0x8026403C => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x4000000u64;
                if b_taken {
                    cur_pc = 0x80264070;
                } else {
                    cur_pc = 0x80264054;
                }
            }
            0x80264054 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80264070;
                } else {
                    cur_pc = 0x8026405C;
                }
            }
            0x8026405C => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80264070u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E2CC; return;
            }
            0x80264070 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7BC8)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80264090;
                } else {
                    cur_pc = 0x80264080;
                }
            }
            0x80264080 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026408Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264264; return;
            }
            0x8026408C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                cur_pc = 0x80264090;
            }
            0x80264090 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80264098u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            0x80264098 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7BCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264134; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802640AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802640ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802640AC => {
                cyc += 24;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x26)) as u64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x1A)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.divu(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.lo;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7BD4)) as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.divu(n.r[8] as u32, n.r[9] as u32);
                n.r[12] = n.hi;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x1B)) as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x7BD8)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80264110;
                } else {
                    cur_pc = 0x8026410C;
                }
            }
            0x8026410C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026410C); return;
            }
            0x80264110 => {
                cyc += 3;
                n.r[6] = 0x18u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80264120;
                } else {
                    cur_pc = 0x8026411C;
                }
            }
            0x8026411C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026411C); return;
            }
            0x80264120 => {
                cyc += 4;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF80264130u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x80264130 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                cur_pc = 0x80264134;
            }
            0x80264134 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7BD0)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802641CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264144 => {
                cyc += 24;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[24] as u32).wrapping_add(0x26)) as u64;
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x1A)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.divu(n.r[8] as u32, n.r[9] as u32);
                n.r[15] = n.lo;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7BD5)) as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.divu(n.r[15] as u32, n.r[12] as u32);
                n.r[13] = n.hi;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1B)) as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x7BD8)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x5A)) as i16 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802641A8;
                } else {
                    cur_pc = 0x802641A4;
                }
            }
            0x802641A4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802641A4); return;
            }
            0x802641A8 => {
                cyc += 3;
                n.r[6] = 0x18u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802641B8;
                } else {
                    cur_pc = 0x802641B4;
                }
            }
            0x802641B4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802641B4); return;
            }
            0x802641B8 => {
                cyc += 4;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF802641C8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x802641C8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                cur_pc = 0x802641CC;
            }
            0x802641CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802641D4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802641d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802641D4 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[9];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026420C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7BFE)) as u64;
                cur_pc = 0x80264214;
            }
            0x80264214 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80264254;
                } else {
                    cur_pc = 0x80264224;
                }
            }
            0x80264224 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[24];
                if b_taken {
                    cur_pc = 0x80264254;
                } else {
                    cur_pc = 0x8026423C;
                }
            }
            0x8026423C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80264248u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF93D8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80264248 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), n.r[25] as u8);
                cur_pc = 0x80264254;
            }
            0x80264254 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264264(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264264 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7BC8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x80264298;
                }
            }
            0x80264298 => {
                cyc += 6;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[1] as u32).wrapping_sub(0x69F4)) as i32 as i64 as u64;
                let j_tgt = n.r[24] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802642B0 => {
                cyc += 7;
                n.r[25] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D52), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802642CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802642cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802642CC => {
                cyc += 22;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7BC0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.lo;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D50), n.r[14] as u16);
                n.r[24] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8026432C;
                } else {
                    cur_pc = 0x80264324;
                }
            }
            0x80264324 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x80264350;
                } else {
                    cur_pc = 0x8026432C;
                }
            }
            0x8026432C => {
                cyc += 10;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7D50)) as i16 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[9] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = n.r[9];
                n.div(n.r[16] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[16] = n.r[10];
                cur_pc = 0x80264350;
            }
            0x80264350 => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7D50)) as i16 as i64 as u64;
                n.r[11] = 0x3u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D52), n.r[12] as u8);
                n.r[1] = if (n.r[13] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264374; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264374 => {
                cyc += 10;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D52), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xAu64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D50), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x8026439C;
                }
            }
            0x8026439C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802643B8;
                } else {
                    cur_pc = 0x802643AC;
                }
            }
            0x802643AC => {
                cyc += 4;
                n.r[8] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), n.r[8] as u16);
                cur_pc = 0x802643B8;
            }
            0x802643B8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802643C8;
                }
            }
            0x802643C8 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C01), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802643D8;
                }
            }
            0x802643D8 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7D52)) as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D53), n.r[11] as u8);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264418; return;
                } else {
                    cur_pc = 0x80264408;
                }
            }
            0x80264408 => {
                cyc += 4;
                n.r[15] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D52), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264424; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264418; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264418(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264418 => {
                cyc += 4;
                n.r[24] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D52), n.r[24] as u8);
                cur_pc = 0x80264424;
            }
            0x80264424 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80264470;
                } else {
                    cur_pc = 0x80264444;
                }
            }
            0x80264444 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7BFE)) as u64;
                n.r[10] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), n.r[10] as u16);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B50), n.r[12] as u32);
                cur_pc = 0x80264470;
            }
            0x80264470 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x7D53)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802644AC; return;
                } else {
                    cur_pc = 0x80264484;
                }
            }
            0x80264484 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802644AC; return;
                } else {
                    cur_pc = 0x80264494;
                }
            }
            0x80264494 => {
                cyc += 7;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7C01)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[15];
                n.w8((n.r[1] as u32).wrapping_add(0x7BFE), n.r[16] as u8);
                n.cycles = cyc; n.pc = 0x802644AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802644ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802644AC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7D53)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802644C0;
                }
            }
            0x802644C0 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7D52)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802644D4;
                }
            }
            0x802644D4 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802644E4;
                }
            }
            0x802644E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFE), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x802644EC;
                }
            }
            0x802644EC => {
                cyc += 22;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[24] = 0xAu64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFF6A0)) as i32 as i64 as u64;
                n.divu(n.r[14] as u32, n.r[1] as u32);
                n.r[15] = n.lo;
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D50), n.r[25] as u16);
                n.r[9] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (-63i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026455C; return;
                } else {
                    cur_pc = 0x80264544;
                }
            }
            0x80264544 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7BFE)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF93EC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026455Cu64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BC8), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026455c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026455C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264A1C; return;
                } else {
                    cur_pc = 0x80264570;
                }
            }
            0x80264570 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1301u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x802645F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802645f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802645F0 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0x500000u64;
                n.r[24] = n.r[24] | 0x4340u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFCFF0000u64;
                n.r[9] = n.r[9] | 0x97FFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFF2C0000u64;
                n.r[11] = n.r[11] | 0xFE7Fu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = 0xFFu64;
                n.r[9] = 0x20u64;
                n.cycles = cyc; n.pc = 0x80264670; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264670(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264670 => {
                cyc += 12;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), 0u32);
                cur_pc = 0x8026469C;
            }
            0x8026469C => {
                cyc += 22;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFD100000u64;
                n.r[12] = n.r[12] | 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7D52)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7BDC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802646F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802646f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802646F0 => {
                cyc += 12;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & 0x1FFu64;
                n.r[15] = ((n.r[24] as u32) << 9) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                cur_pc = 0x8026471C;
            }
            0x8026471C => {
                cyc += 22;
                n.r[9] = 0x7080000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFFFu64;
                n.r[11] = ((n.r[10] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264770; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264770 => {
                cyc += 12;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.r[12] = n.r[11] | n.r[1];
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFu64;
                n.r[8] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[8] | n.r[1];
                cur_pc = 0x8026479C;
            }
            0x8026479C => {
                cyc += 22;
                n.r[10] = n.r[9] | 0xFCu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802647F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802647f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802647F0 => {
                cyc += 12;
                n.r[14] = n.r[13] & 0x1FFu64;
                n.r[24] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = n.r[24] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x80000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                cur_pc = 0x8026481C;
            }
            0x8026481C => {
                cyc += 22;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFFu64;
                n.r[24] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.r[15] = n.r[24] | n.r[1];
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0xFFFu64;
                n.r[12] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[13] = n.r[12] | 0xFCu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                cur_pc = 0x80264870;
            }
            0x80264870 => {
                cyc += 7;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264894; return;
                } else {
                    cur_pc = 0x8026488C;
                }
            }
            0x8026488C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264898; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264894; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264894 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80264898;
            }
            0x80264898 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7D50)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802648B8;
                } else {
                    cur_pc = 0x802648B0;
                }
            }
            0x802648B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    cur_pc = 0x802648BC;
                } else {
                    cur_pc = 0x802648B8;
                }
            }
            0x802648B8 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802648BC;
            }
            0x802648BC => {
                cyc += 14;
                n.r[15] = n.r[17] & 0xFFFu64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[8] = n.r[25] | n.r[1];
                n.r[24] = n.r[16] & 0xFFFu64;
                n.r[9] = n.r[24] | n.r[8];
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802648FC;
                } else {
                    cur_pc = 0x802648F4;
                }
            }
            0x802648F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264900; return;
                } else {
                    cur_pc = 0x802648FC;
                }
            }
            0x802648FC => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80264900; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264900(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264900 => {
                cyc += 19;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r[16] & 0xFFFu64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 10) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80264954;
                } else {
                    cur_pc = 0x8026494C;
                }
            }
            0x8026494C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264958; return;
                } else {
                    cur_pc = 0x80264954;
                }
            }
            0x80264954 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80264958; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264958(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264958 => {
                cyc += 29;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7D50)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0xFFFFu64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.r[24] = n.r[12] | n.r[25];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB2000000u64;
                n.r[14] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x400u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026469C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802649CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802649cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802649CC => {
                cyc += 21;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x1301u64;
                n.r[25] = 0x80000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80264A1C;
            }
            0x80264A1C => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264a34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264A34 => {
                cyc += 33;
                n.r[5] = n.r[5] & 0xFFFFu64;
                n.r[1] = 0x1770u64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                n.r[24] = n.hi;
                n.r[14] = n.lo;
                n.r[5] = n.r[24];
                n.r[25] = n.r[5] & 0xFFFFu64;
                n.r[5] = n.r[25];
                n.r[1] = 0x258u64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                n.r[11] = n.hi;
                n.r[8] = n.lo;
                n.r[5] = n.r[11];
                n.r[12] = n.r[5] & 0xFFFFu64;
                n.r[5] = n.r[12];
                n.r[1] = 0x64u64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[4] as u32, n.r[15] as u8);
                n.r[15] = n.hi;
                n.r[13] = n.lo;
                n.r[5] = n.r[15];
                n.r[24] = n.r[5] & 0xFFFFu64;
                n.r[5] = n.r[24];
                n.r[1] = 0xAu64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x1), n.r[9] as u8);
                n.r[10] = 0x3Au64;
                n.r[9] = n.hi;
                n.w8((n.r[4] as u32).wrapping_add(0x2), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x80264AB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264ab4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264AB4 => {
                cyc += 14;
                n.r[5] = n.r[9];
                n.r[10] = n.r[5] & 0xFFFFu64;
                n.r[25] = n.lo;
                n.r[5] = n.r[10];
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = 0x2Eu64;
                n.r[12] = ((n.r[5] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x3), n.r[14] as u8);
                n.w8((n.r[4] as u32).wrapping_add(0x4), n.r[8] as u8);
                n.w8((n.r[4] as u32).wrapping_add(0x5), n.r[11] as u8);
                n.w8((n.r[4] as u32).wrapping_add(0x6), n.r[12] as u8);
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[4] as u32).wrapping_add(0x7), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80264AEC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                cur_pc = 0x80264AF4;
            }
            0x80264AF4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                n.w16((n.r[29] as u32).wrapping_add(0x2), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264B80; return;
                } else {
                    cur_pc = 0x80264B04;
                }
            }
            0x80264B04 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7B54)) as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264B80; return;
                } else {
                    cur_pc = 0x80264B18;
                }
            }
            0x80264B18 => {
                cyc += 3;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264B64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264B24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264b24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264B24 => {
                cyc += 16;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7B54)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7B58)) as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2), n.r[11] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80264B24; return; }
                    cur_pc = 0x80264B24;
                } else {
                    cur_pc = 0x80264B64;
                }
            }
            0x80264B64 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x36)) as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BF6), n.r[25] as u16);
                cur_pc = 0x80264B80;
            }
            0x80264B80 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7BF6)) as u64;
                n.r[1] = 0xEA60u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80264B9C;
                } else {
                    cur_pc = 0x80264B98;
                }
            }
            0x80264B98 => {
                cyc += 2;
                n.w16((n.r[1] as u32).wrapping_add(0x7BF6), 0u64 as u16);
                cur_pc = 0x80264B9C;
            }
            0x80264B9C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80264BA4 => {
                cyc += 5;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264C08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264BB8; return;
                }
            }
            0x80264BB4 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264BB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264bb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264BB8 => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x69E0)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80264BD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80264C10;
                } else {
                    cur_pc = 0x80264BD8;
                }
            }
            0x80264BD8 => {
                cyc += 3;
                n.r[15] = 0x5u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80264C10;
                } else {
                    cur_pc = 0x80264BE4;
                }
            }
            0x80264BE4 => {
                cyc += 3;
                n.r[24] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x80264C10;
                } else {
                    cur_pc = 0x80264BF0;
                }
            }
            0x80264BF0 => {
                cyc += 3;
                n.r[25] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x80264C10;
                } else {
                    cur_pc = 0x80264BFC;
                }
            }
            0x80264BFC => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80264C10;
                } else {
                    cur_pc = 0x80264C08;
                }
            }
            0x80264C08 => {
                cyc += 3;
                n.r[9] = 0x3u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[9] as u8);
                cur_pc = 0x80264C10;
            }
            0x80264C10 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80264C20 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x80264C30;
            }
            0x80264C30 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D75), 0u64 as u8);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80264C30; return; }
                    cur_pc = 0x80264C30;
                } else {
                    n.cycles = cyc; n.pc = 0x80264C60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264c60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264C60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80264C68u64;
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x80264C68 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4698), n.r[2] as u32);
                n.r[8] = 0x5F50000u64;
                n.r[8] = n.r[8] | 0xE0FFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = n.r[9] == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC8), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80264C9C;
                } else {
                    cur_pc = 0x80264C88;
                }
            }
            0x80264C88 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FC0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1587), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80264CA4;
                } else {
                    cur_pc = 0x80264C9C;
                }
            }
            0x80264C9C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1587), 0u64 as u8);
                cur_pc = 0x80264CA4;
            }
            0x80264CA4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80264CB4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1587)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                let b_taken = n.r[15] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1587), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264D08; return;
                } else {
                    cur_pc = 0x80264CF0;
                }
            }
            0x80264CF0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264D08; return;
                } else {
                    cur_pc = 0x80264D00;
                }
            }
            0x80264D00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80264D08u64;
                n.r[4] = 0x48u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264d08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264D08 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (201i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80264D20;
                } else {
                    cur_pc = 0x80264D18;
                }
            }
            0x80264D18 => {
                cyc += 3;
                n.r[9] = 0xC8u64;
                n.w16((n.r[29] as u32).wrapping_add(0x36), n.r[9] as u16);
                cur_pc = 0x80264D20;
            }
            0x80264D20 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802650FC; return;
                } else {
                    cur_pc = 0x80264D34;
                }
            }
            0x80264D34 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802650FC; return;
                } else {
                    cur_pc = 0x80264D44;
                }
            }
            0x80264D44 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80264D68;
                } else {
                    cur_pc = 0x80264D54;
                }
            }
            0x80264D54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x24u64;
                n.r[31] = 0xFFFFFFFF80264D68u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80264D68 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1B), 0u64 as u8);
                n.r[1] = if (n.r[14] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264DD4; return;
                } else {
                    cur_pc = 0x80264D7C;
                }
            }
            0x80264D7C => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7D75)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264DAC; return;
                } else {
                    cur_pc = 0x80264DA0;
                }
            }
            0x80264DA0 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1B), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264DB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264DAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264dac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264DAC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                cur_pc = 0x80264DB8;
            }
            0x80264DB8 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80264DD4;
                } else {
                    cur_pc = 0x80264DC8;
                }
            }
            0x80264DC8 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264D7C; return;
                } else {
                    cur_pc = 0x80264DD4;
                }
            }
            0x80264DD4 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802650C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80264DE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264de0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264DE0 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D60), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D64), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D62), n.r[10] as u16);
                n.r[1] = 0x5u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[4] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.r[5] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as i32) >> 16) as i64 as u64;
                cur_pc = 0x80264E60;
            }
            0x80264E60 => {
                cyc += 5;
                n.r[4] = n.r[14];
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u16);
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80264E74u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264e74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264E74 => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[2] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D6A), n.r[11] as u16);
                n.r[4] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80264EB0u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x80264EB0 => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[2] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D6C), n.r[8] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[12] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264F00; return;
                } else {
                    cur_pc = 0x80264EF8;
                }
            }
            0x80264EF8 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264F00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264f00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264F00 => {
                cyc += 17;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D70), n.r[12] as u16);
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF80264F44u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D6E), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x80264F44 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[14] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x6), n.r[14] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[4] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80264F7Cu64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264f7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264F7C => {
                cyc += 27;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFFFFFFFE0Cu64;
                n.r[11] = ((n.r[2] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x8), n.r[11] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x1F4u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D73), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80264FE8u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D74), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80264fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80264FE8 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D76), n.r[2] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D72), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D7C), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x5u64;
                n.r[10] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D75), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x80265068; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265068(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265068 => {
                cyc += 23;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFA0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D78), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x69C0));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7D80));
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D7B), 0u64 as u8);
                cur_pc = 0x802650C0;
            }
            0x802650C0 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802650FC;
                } else {
                    cur_pc = 0x802650EC;
                }
            }
            0x802650EC => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80264D44; return;
                } else {
                    cur_pc = 0x802650FC;
                }
            }
            0x802650FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026510c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026510C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF8026511Cu64;
                n.cycles = cyc; n.pc = 0x80265428; return;
            }
            0x8026511C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80265124u64;
                n.cycles = cyc; n.pc = 0x8026513C; return;
            }
            0x80265124 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026512Cu64;
                n.cycles = cyc; n.pc = 0x80265E48; return;
            }
            0x8026512C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026513C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x80265148;
            }
            0x80265148 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265404; return;
                } else {
                    cur_pc = 0x80265174;
                }
            }
            0x80265174 => {
                cyc += 7;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[13] as i64) < 0;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x802651A0;
                } else {
                    cur_pc = 0x80265190;
                }
            }
            0x80265190 => {
                cyc += 4;
                n.r[14] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 16) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802651AC; return;
                } else {
                    cur_pc = 0x802651A0;
                }
            }
            0x802651A0 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x802651AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802651ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802651AC => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x802651F4;
                } else {
                    cur_pc = 0x802651E4;
                }
            }
            0x802651E4 => {
                cyc += 4;
                n.r[8] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as i32) >> 16) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x80265200;
                } else {
                    cur_pc = 0x802651F4;
                }
            }
            0x802651F4 => {
                cyc += 4;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u16);
                cur_pc = 0x80265200;
            }
            0x80265200 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[6] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80265230u64;
                n.r[7] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265230 => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8026528C;
                } else {
                    cur_pc = 0x80265260;
                }
            }
            0x80265260 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x7D80));
                n.fpu_s(60, 0, 18, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802652B0; return;
                } else {
                    cur_pc = 0x8026528C;
                }
            }
            0x8026528C => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x1u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D75), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265404; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802652B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802652b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802652B0 => {
                cyc += 31;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.fpu_s(3, 18, 10, 16);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7D80));
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[24] as u32);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.fpu_s(2, 4, 18, 8);
                n.fpu_w(32, 18, 10);
                n.fpu_s(13, 6, 4, 0);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(3, 8, 18, 16);
                n.r[15] = n.fpu_mfc1(6);
                n.w16((n.r[29] as u32).wrapping_add(0x22), n.r[15] as u16);
                n.fpu_s(2, 6, 8, 4);
                n.fpu_s(13, 10, 6, 0);
                n.r[25] = n.fpu_mfc1(10);
                let b_taken = (n.r[8] as i64) < 0;
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265370; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026532C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026532c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026532C => {
                cyc += 17;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7D60)) as i16 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D60), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x8026539C;
                } else {
                    cur_pc = 0x80265370;
                }
            }
            0x80265370 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, n.r[11] as u16);
                cur_pc = 0x8026539C;
            }
            0x8026539C => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802653D8; return;
                } else {
                    cur_pc = 0x802653A8;
                }
            }
            0x802653A8 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265404; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802653D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802653d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802653D8 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[10] as u16);
                cur_pc = 0x80265404;
            }
            0x80265404 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265148; return;
                } else {
                    cur_pc = 0x80265418;
                }
            }
            0x80265418 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80265428 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x80265434;
            }
            0x80265434 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7D75)) as u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8026546C;
                } else {
                    cur_pc = 0x8026545C;
                }
            }
            0x8026545C => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8026546C;
                } else {
                    cur_pc = 0x80265464;
                }
            }
            0x80265464 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802659B4; return;
                } else {
                    cur_pc = 0x8026546C;
                }
            }
            0x8026546C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80265474u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80265A0C; return;
            }
            0x80265474 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802659B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026547C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026547c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026547C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80265484u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80265B7C; return;
            }
            0x80265484 => {
                cyc += 29;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7FCC)) as i16 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x7FCA)) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[25] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[24] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265508; return;
                } else {
                    cur_pc = 0x802654F8;
                }
            }
            0x802654F8 => {
                cyc += 5;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80265508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265508 => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80265544;
                } else {
                    cur_pc = 0x80265540;
                }
            }
            0x80265540 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                cur_pc = 0x80265544;
            }
            0x80265544 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265584; return;
                } else {
                    cur_pc = 0x8026557C;
                }
            }
            0x8026557C => {
                cyc += 3;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80265584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265584 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802655C4;
                } else {
                    cur_pc = 0x802655BC;
                }
            }
            0x802655BC => {
                cyc += 3;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                cur_pc = 0x802655C4;
            }
            0x802655C4 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265600; return;
                } else {
                    cur_pc = 0x802655FC;
                }
            }
            0x802655FC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80265600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265600(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265600 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026563C;
                } else {
                    cur_pc = 0x80265638;
                }
            }
            0x80265638 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                cur_pc = 0x8026563C;
            }
            0x8026563C => {
                cyc += 14;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026567C; return;
                } else {
                    cur_pc = 0x80265674;
                }
            }
            0x80265674 => {
                cyc += 3;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8026567C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026567c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026567C => {
                cyc += 14;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[11] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802656BC;
                } else {
                    cur_pc = 0x802656B4;
                }
            }
            0x802656B4 => {
                cyc += 3;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                cur_pc = 0x802656BC;
            }
            0x802656BC => {
                cyc += 11;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[8];
                n.r[5] = n.r[12];
                n.r[31] = 0xFFFFFFFF802656E8u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x802656E8 => {
                cyc += 12;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[9] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[10];
                n.r[5] = n.r[9];
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80265718u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265718(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265718 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80265784;
                } else {
                    cur_pc = 0x80265744;
                }
            }
            0x80265744 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80265758;
                } else {
                    cur_pc = 0x80265750;
                }
            }
            0x80265750 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                if b_taken {
                    cur_pc = 0x8026575C;
                } else {
                    cur_pc = 0x80265758;
                }
            }
            0x80265758 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x8026575C;
            }
            0x8026575C => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x1B)) as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1B), n.r[14] as u8);
                cur_pc = 0x80265784;
            }
            0x80265784 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265884; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265798; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265798(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265798 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D60), n.r[25] as u16);
                n.r[9] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D64), n.r[12] as u16);
                n.r[13] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x18), n.r[25] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80265818;
            }
            0x80265818 => {
                cyc += 5;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265834; return;
                } else {
                    cur_pc = 0x8026582C;
                }
            }
            0x8026582C => {
                cyc += 3;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x18), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x80265834; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265834 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80265864;
                } else {
                    cur_pc = 0x8026585C;
                }
            }
            0x8026585C => {
                cyc += 3;
                n.r[10] = 0x5u64;
                n.w8((n.r[15] as u32).wrapping_add(0x1B), n.r[10] as u8);
                cur_pc = 0x80265864;
            }
            0x80265864 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D7A), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265914; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265884 => {
                cyc += 26;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D60), n.r[9] as u16);
                n.r[15] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D64), n.r[13] as u16);
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802658F4;
                } else {
                    cur_pc = 0x802658EC;
                }
            }
            0x802658EC => {
                cyc += 3;
                n.r[9] = 0x5u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1B), n.r[9] as u8);
                cur_pc = 0x802658F4;
            }
            0x802658F4 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x1u64;
                n.r[13] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D7A), n.r[24] as u8);
                cur_pc = 0x80265914;
            }
            0x80265914 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026595C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265924; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265924(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265924 => {
                cyc += 9;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7D75)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026595C;
                } else {
                    cur_pc = 0x80265948;
                }
            }
            0x80265948 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x24u64;
                n.r[31] = 0xFFFFFFFF8026595Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026595C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x2u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x7D75)) as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80265990;
                } else {
                    cur_pc = 0x80265984;
                }
            }
            0x80265984 => {
                cyc += 4;
                n.r[14] = 0x6u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCD4), n.r[14] as u8);
                cur_pc = 0x80265990;
            }
            0x80265990 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x4u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D75), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802659E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802659B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802659b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802659B4 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802659E8;
                } else {
                    cur_pc = 0x802659E0;
                }
            }
            0x802659E0 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.w8((n.r[12] as u32).wrapping_add(0x15), n.r[9] as u8);
                cur_pc = 0x802659E8;
            }
            0x802659E8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265434; return;
                } else {
                    cur_pc = 0x802659FC;
                }
            }
            0x802659FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80265A0C => {
                cyc += 15;
                n.r[14] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[24] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80265A44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265a44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265A44 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2), n.r[11] as u16);
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x80265A8C;
            }
            0x80265A8C => {
                cyc += 9;
                n.r[14] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[8] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[24] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.w16(n.r[29] as u32, n.r[25] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u16);
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x80265ACC;
                } else {
                    cur_pc = 0x80265AB0;
                }
            }
            0x80265AB0 => {
                cyc += 7;
                n.r[10] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.r[13] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265AD4; return;
                } else {
                    cur_pc = 0x80265ACC;
                }
            }
            0x80265ACC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265B74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265AD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265ad4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265AD4 => {
                cyc += 31;
                n.r[11] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[24] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w16(n.r[29] as u32, n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x80265B68;
                } else {
                    cur_pc = 0x80265B50;
                }
            }
            0x80265B50 => {
                cyc += 6;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80265B70;
                } else {
                    cur_pc = 0x80265B68;
                }
            }
            0x80265B68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x80265B74;
                } else {
                    cur_pc = 0x80265B70;
                }
            }
            0x80265B70 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x80265B74;
            }
            0x80265B74 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265b7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265B7C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                n.r[1] = 0x28u64;
                cur_pc = 0x80265B88;
            }
            0x80265B88 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = (n.r[15] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80265BAC;
                } else {
                    cur_pc = 0x80265BA4;
                }
            }
            0x80265BA4 => {
                cyc += 3;
                n.r[24] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                cur_pc = 0x80265BAC;
            }
            0x80265BAC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80265BD0;
                } else {
                    cur_pc = 0x80265BBC;
                }
            }
            0x80265BBC => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80265BD0;
                } else {
                    cur_pc = 0x80265BC8;
                }
            }
            0x80265BC8 => {
                cyc += 3;
                n.r[9] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                cur_pc = 0x80265BD0;
            }
            0x80265BD0 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7D76)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265C20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265C10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265c10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265C10 => {
                cyc += 5;
                n.r[8] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[10] as u16);
                cur_pc = 0x80265C20;
            }
            0x80265C20 => {
                cyc += 11;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7D78), n.r[11] as u16);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[24] = n.r[14] & 0x3FFu64;
                if b_taken {
                    cur_pc = 0x80265C58;
                } else {
                    cur_pc = 0x80265C4C;
                }
            }
            0x80265C4C => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80265C58;
                } else {
                    cur_pc = 0x80265C54;
                }
            }
            0x80265C54 => {
                cyc += 2;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                cur_pc = 0x80265C58;
            }
            0x80265C58 => {
                cyc += 12;
                n.r[4] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.r[4] = n.r[25];
                n.r[15] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[1] = 0xFFFu64;
                n.div(n.r[4] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                n.w16((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u16);
                n.r[31] = 0xFFFFFFFF80265C88u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x802D9830; return;
            }
            0x80265C88 => {
                cyc += 11;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[1] = 0xFFFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x22), n.r[2] as u16);
                n.r[9] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.div(n.r[4] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[4] = n.r[10];
                n.r[31] = 0xFFFFFFFF80265CB4u64;
                n.cycles = cyc; n.pc = 0x802D98A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265cb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265CB4 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u16);
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x1C)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80265CF0;
                } else {
                    cur_pc = 0x80265CE8;
                }
            }
            0x80265CE8 => {
                cyc += 3;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1C), n.r[15] as u8);
                cur_pc = 0x80265CF0;
            }
            0x80265CF0 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x1C)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265D28; return;
                } else {
                    cur_pc = 0x80265D20;
                }
            }
            0x80265D20 => {
                cyc += 3;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1C), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x80265D28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265d28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265D28 => {
                cyc += 22;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1C)) as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[10] as u32);
                n.r[1] = if (n.r[14] as i64) < (1024i64) { 1 } else { 0 };
                n.r[13] = n.lo;
                n.r[11] = ((n.r[13] as i32) >> 15) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1E), n.r[11] as u16);
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x1C)) as u64;
                n.multu(n.r[25] as u32, n.r[12] as u32);
                n.r[24] = n.lo;
                n.r[15] = ((n.r[24] as i32) >> 15) as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x80265DA0;
                } else {
                    cur_pc = 0x80265D80;
                }
            }
            0x80265D80 => {
                cyc += 9;
                n.r[9] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCC), n.r[10] as u16);
                n.r[13] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCA), n.r[8] as u16);
                cur_pc = 0x80265DA0;
            }
            0x80265DA0 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (1024i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[25] as i64) < (2048i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265DD4; return;
                } else {
                    cur_pc = 0x80265DB0;
                }
            }
            0x80265DB0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265DD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265DB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265db8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265DB8 => {
                cyc += 8;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCC), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCA), n.r[14] as u16);
                cur_pc = 0x80265DD4;
            }
            0x80265DD4 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (3072i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80265E0C;
                } else {
                    cur_pc = 0x80265DE4;
                }
            }
            0x80265DE4 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80265E0C;
                } else {
                    cur_pc = 0x80265DEC;
                }
            }
            0x80265DEC => {
                cyc += 9;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCC), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCA), n.r[13] as u16);
                cur_pc = 0x80265E0C;
            }
            0x80265E0C => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (3072i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80265E38;
                } else {
                    cur_pc = 0x80265E1C;
                }
            }
            0x80265E1C => {
                cyc += 8;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCC), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7FCA), n.r[24] as u16);
                cur_pc = 0x80265E38;
            }
            0x80265E38 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265e48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265E48 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xCD3)) as u64;
                n.r[15] = 0x5F50000u64;
                n.r[15] = n.r[15] | 0xE0FFu64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = n.r[25] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265F1C; return;
                } else {
                    cur_pc = 0x80265E84;
                }
            }
            0x80265E84 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                cur_pc = 0x80265E8C;
            }
            0x80265E8C => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265EE8; return;
                } else {
                    cur_pc = 0x80265EB8;
                }
            }
            0x80265EB8 => {
                cyc += 12;
                n.r[13] = 0x3u64;
                n.w8((n.r[11] as u32).wrapping_add(0x15), n.r[13] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D73), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265EF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80265EE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265ee8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265EE8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                cur_pc = 0x80265EF4;
            }
            0x80265EF4 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265E8C; return;
                } else {
                    cur_pc = 0x80265F00;
                }
            }
            0x80265F00 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCD3), 0u64 as u8);
                n.r[10] = 0x5F50000u64;
                n.r[10] = n.r[10] | 0xE0FFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC8), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80265F6C;
                } else {
                    cur_pc = 0x80265F1C;
                }
            }
            0x80265F1C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FC8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC8), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80265F6C;
                } else {
                    cur_pc = 0x80265F34;
                }
            }
            0x80265F34 => {
                cyc += 15;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FC4)) as i32 as i64 as u64;
                n.r[11] = 0x6u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCD4), n.r[11] as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D75), n.r[14] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[25] as u8);
                cur_pc = 0x80265F6C;
            }
            0x80265F6C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0xCD4)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802661D8; return;
                } else {
                    cur_pc = 0x80265F7C;
                }
            }
            0x80265F7C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.cycles = cyc; n.pc = 0x80265F80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80265f80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80265F80 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80265FB0;
                } else {
                    cur_pc = 0x80265FAC;
                }
            }
            0x80265FAC => {
                cyc += 2;
                n.w8((n.r[13] as u32).wrapping_add(0x15), 0u64 as u8);
                cur_pc = 0x80265FB0;
            }
            0x80265FB0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80265F80; return; }
                    cur_pc = 0x80265F80;
                } else {
                    cur_pc = 0x80265FC4;
                }
            }
            0x80265FC4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                cur_pc = 0x80265FC8;
            }
            0x80265FC8 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266064; return;
                } else {
                    cur_pc = 0x80265FF4;
                }
            }
            0x80265FF4 => {
                cyc += 11;
                n.r[6] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[6] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[7] as u32) << 5) as i32 as i64 as u64;
                n.r[7] = n.r[11];
                n.r[6] = n.r[12];
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0xD0C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266020u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0xD14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

