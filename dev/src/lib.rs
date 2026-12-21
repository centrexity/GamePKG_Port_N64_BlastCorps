// Dev crate mounting the exact packaged `blast-corps/source/src/` modules
// against the local GamePKG 0.4.2 dev shim for headless verification & tests.

pub mod gamepkg;

#[path = "../../blast-corps/source/src/inflate.rs"]
pub mod inflate;
#[path = "../../blast-corps/source/src/input.rs"]
pub mod input;
#[path = "../../blast-corps/source/src/n64/mod.rs"]
pub mod n64;
#[path = "../../blast-corps/source/src/native.rs"]
pub mod native;
#[path = "../../blast-corps/source/src/overlay.rs"]
pub mod overlay;
#[path = "../../blast-corps/source/src/recomp/mod.rs"]
pub mod recomp;
#[path = "../../blast-corps/source/src/runtime.rs"]
pub mod runtime;
#[path = "../../blast-corps/source/src/sha1.rs"]
pub mod sha1;
#[path = "../../blast-corps/source/src/video.rs"]
pub mod video;

#[cfg(test)]
mod tests;
