//! N64 subsystem stubs. Each module mirrors one part of the decomp
//! and grows into the real port in Phases 1-5. The R4300i CPU is
//! timing only — there is NO MIPS execution anywhere in this port.

pub mod assets;
pub mod audio;
pub mod blast;
pub mod boot;
pub mod cpu;
pub mod crc;
pub mod deflate;
pub mod e5fa0;
pub mod engine;
pub mod f3d;
pub mod frontend;
pub mod game;
pub mod gu;
pub mod init_asm;
pub mod framehash;
pub mod gameplay;
pub mod intro;
pub mod leveldata;
pub mod leveldata_table;
pub mod matrices;
pub mod level;
pub mod pak;
pub mod raster;
pub mod rdp;
pub mod rom;
pub mod rsp;
pub mod rzip;
pub mod segments;
pub mod sha1;
pub mod tables;
pub mod vehicle_select;
pub mod vehicles;
pub mod vi;
pub mod world_view;
pub mod yoshi;
