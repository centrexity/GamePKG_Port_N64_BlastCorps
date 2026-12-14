//! R4300i CPU: TIMING ONLY.
//!
//! There is NO MIPS execution in this port. This module exists so
//! that cycle counts recovered from the decomp (delays, timers,
//! `osGetTime` values) can be converted to host time. The game
//! logic itself is ported as Rust; the CPU never runs.
//!
//! R4300i clock: 93.75 MHz (half the 187.5 MHz system clock, the
//! standard N64 figure used by the decomp's timing code).

/// R4300i clock rate in Hz.
pub const CPU_HZ: u64 = 93_750_000;
/// CPU cycles per NTSC field (60 Hz).
pub const CYCLES_PER_NTSC_FIELD: u64 = CPU_HZ / 60;
/// CPU cycles per PAL field (50 Hz).
pub const CYCLES_PER_PAL_FIELD: u64 = CPU_HZ / 50;

/// Convert CPU cycles to nanoseconds.
pub fn cycles_to_ns(cycles: u64) -> u64 {
    cycles * 1_000_000_000 / CPU_HZ
}

/// Convert nanoseconds to CPU cycles.
pub fn ns_to_cycles(ns: u64) -> u64 {
    ns * CPU_HZ / 1_000_000_000
}

/// Convert CPU cycles to whole NTSC fields (60 Hz).
pub fn cycles_to_ntsc_fields(cycles: u64) -> u64 {
    cycles / CYCLES_PER_NTSC_FIELD
}

