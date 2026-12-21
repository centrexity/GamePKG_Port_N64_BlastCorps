// Blast Corps (Nintendo 64, 1997) — 100% Rust Statically Compiled Port for GamePKG.
// Zero Cargo dependencies, zero unsafe, zero C, zero runtime emulation.
// All platform services go through the injected GamePKG 0.4.x compatibility layer.

pub mod inflate;
pub mod input;
pub mod n64;
pub mod native;
pub mod overlay;
pub mod recomp;
pub mod runtime;
pub mod sha1;
pub mod video;

pub fn game_main() {
    runtime::game_main();
}
