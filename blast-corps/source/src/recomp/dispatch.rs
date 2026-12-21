// Top-level O(1) page-bucketed static PC dispatcher for Blast Corps (USA) (Rev 1).
// Zero runtime instruction fetch or opcode decode.

use crate::n64::N64;

fn dispatch_lo(n: &mut N64, page: u32) {
    match page {
        0 => crate::recomp::c_000::dispatch(n),
        1 => crate::recomp::c_001::dispatch(n),
        2 => crate::recomp::c_002::dispatch(n),
        3 => crate::recomp::c_003::dispatch(n),
        4 => crate::recomp::c_004::dispatch(n),
        5 => crate::recomp::c_005::dispatch(n),
        6 => crate::recomp::c_006::dispatch(n),
        7 => crate::recomp::c_007::dispatch(n),
        8 => crate::recomp::c_008::dispatch(n),
        9 => crate::recomp::c_009::dispatch(n),
        10 => crate::recomp::c_010::dispatch(n),
        11 => crate::recomp::c_011::dispatch(n),
        12 => crate::recomp::c_012::dispatch(n),
        13 => crate::recomp::c_013::dispatch(n),
        14 => crate::recomp::c_014::dispatch(n),
        15 => crate::recomp::c_015::dispatch(n),
        16 => crate::recomp::c_016::dispatch(n),
        28 => crate::recomp::c_028::dispatch(n),
        29 => crate::recomp::c_029::dispatch(n),
        30 => crate::recomp::c_030::dispatch(n),
        47 => crate::recomp::c_047::dispatch(n),
        48 => crate::recomp::c_048::dispatch(n),
        49 => crate::recomp::c_049::dispatch(n),
        50 => crate::recomp::c_050::dispatch(n),
        51 => crate::recomp::c_051::dispatch(n),
        52 => crate::recomp::c_052::dispatch(n),
        53 => crate::recomp::c_053::dispatch(n),
        54 => crate::recomp::c_054::dispatch(n),
        55 => crate::recomp::c_055::dispatch(n),
        56 => crate::recomp::c_056::dispatch(n),
        57 => crate::recomp::c_057::dispatch(n),
        58 => crate::recomp::c_058::dispatch(n),
        59 => crate::recomp::c_059::dispatch(n),
        60 => crate::recomp::c_060::dispatch(n),
        61 => crate::recomp::c_061::dispatch(n),
        62 => crate::recomp::c_062::dispatch(n),
        63 => crate::recomp::c_063::dispatch(n),
        64 => crate::recomp::c_064::dispatch(n),
        65 => crate::recomp::c_065::dispatch(n),
        66 => crate::recomp::c_066::dispatch(n),
        67 => crate::recomp::c_067::dispatch(n),
        68 => crate::recomp::c_068::dispatch(n),
        69 => crate::recomp::c_069::dispatch(n),
        70 => crate::recomp::c_070::dispatch(n),
        71 => crate::recomp::c_071::dispatch(n),
        72 => crate::recomp::c_072::dispatch(n),
        73 => crate::recomp::c_073::dispatch(n),
        74 => crate::recomp::c_074::dispatch(n),
        75 => crate::recomp::c_075::dispatch(n),
        76 => crate::recomp::c_076::dispatch(n),
        _ => n.on_uncompiled(),
    }
}

fn dispatch_hi(n: &mut N64, page: u32) {
    match page {
        77 => crate::recomp::c_077::dispatch(n),
        78 => crate::recomp::c_078::dispatch(n),
        79 => crate::recomp::c_079::dispatch(n),
        80 => crate::recomp::c_080::dispatch(n),
        81 => crate::recomp::c_081::dispatch(n),
        82 => crate::recomp::c_082::dispatch(n),
        83 => crate::recomp::c_083::dispatch(n),
        84 => crate::recomp::c_084::dispatch(n),
        85 => crate::recomp::c_085::dispatch(n),
        86 => crate::recomp::c_086::dispatch(n),
        87 => crate::recomp::c_087::dispatch(n),
        88 => crate::recomp::c_088::dispatch(n),
        89 => crate::recomp::c_089::dispatch(n),
        90 => crate::recomp::c_090::dispatch(n),
        91 => crate::recomp::c_091::dispatch(n),
        92 => crate::recomp::c_092::dispatch(n),
        93 => crate::recomp::c_093::dispatch(n),
        94 => crate::recomp::c_094::dispatch(n),
        95 => crate::recomp::c_095::dispatch(n),
        96 => crate::recomp::c_096::dispatch(n),
        97 => crate::recomp::c_097::dispatch(n),
        98 => crate::recomp::c_098::dispatch(n),
        99 => crate::recomp::c_099::dispatch(n),
        100 => crate::recomp::c_100::dispatch(n),
        101 => crate::recomp::c_101::dispatch(n),
        102 => crate::recomp::c_102::dispatch(n),
        103 => crate::recomp::c_103::dispatch(n),
        104 => crate::recomp::c_104::dispatch(n),
        105 => crate::recomp::c_105::dispatch(n),
        106 => crate::recomp::c_106::dispatch(n),
        107 => crate::recomp::c_107::dispatch(n),
        108 => crate::recomp::c_108::dispatch(n),
        109 => crate::recomp::c_109::dispatch(n),
        110 => crate::recomp::c_110::dispatch(n),
        111 => crate::recomp::c_111::dispatch(n),
        112 => crate::recomp::c_112::dispatch(n),
        113 => crate::recomp::c_113::dispatch(n),
        114 => crate::recomp::c_114::dispatch(n),
        115 => crate::recomp::c_115::dispatch(n),
        116 => crate::recomp::c_116::dispatch(n),
        117 => crate::recomp::c_117::dispatch(n),
        118 => crate::recomp::c_118::dispatch(n),
        119 => crate::recomp::c_119::dispatch(n),
        120 => crate::recomp::c_120::dispatch(n),
        121 => crate::recomp::c_121::dispatch(n),
        122 => crate::recomp::c_122::dispatch(n),
        123 => crate::recomp::c_123::dispatch(n),
        124 => crate::recomp::c_124::dispatch(n),
        125 => crate::recomp::c_125::dispatch(n),
        126 => crate::recomp::c_126::dispatch(n),
        127 => crate::recomp::c_127::dispatch(n),
        _ => n.on_uncompiled(),
    }
}

pub fn dispatch(n: &mut N64) {
    let v_pc = (n.pc & 0x1FFF_FFFF) | 0x8000_0000;
    // Hardware exception vector preambles installed by libultra osInitialize
    if v_pc < 0x8000_0200 {
        n.dispatch_exception_vector(v_pc);
        return;
    }
    if v_pc < 0x801E6000 {
        n.on_uncompiled();
        return;
    }
    n.pc = v_pc;
    let page = (v_pc - 0x801E6000) >> 13;
    if page < 77 {
        dispatch_lo(n, page);
    } else {
        dispatch_hi(n, page);
    }
}
