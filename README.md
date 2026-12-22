# N64 - Blast Corps

**Catalog source — see the port details for current compatibility and requirements.**

[GamePKG host](https://github.com/centrexity/GamePKG) · [All ports](https://github.com/centrexity/GamePKG_Ports) · [Package source](blast-corps/)

| Platform | Package ID |
| --- | --- |
| N64 | `com.sirdorksalot.blastcorps` |

## Port overview

100% Rust statically compiled native port of **Blast Corps (USA) (Rev 1)** for **GamePKG 0.4.x**.

- **Package recipe**: [blast-corps/](blast-corps/)
- **Package ID**: `com.sirdorksalot.blastcorps`
- **Author**: SirDorksAlot
- **Zero Cargo dependencies, zero `unsafe`, zero C, zero runtime emulation**: all three VR4300 MIPS III game segments (`init`, `hd_front_end`, `hd_code` — 28,264 basic blocks / 201,461 instructions) are statically compiled ahead of time into pure Rust (`blast-corps/source/src/recomp/`), paired with a pure-Rust N64 hardware runtime, Fast3D 2.0D HLE RSP, hi-res (1x–4x) RDP rasterizer, and `aspMain` ABI1 HLE audio synthesizer built exclusively on GamePKG's audited `game_main` native services SDK.
- **Cross-architecture SIMD**: uses GamePKG compile-time SIMD (`simd_f32x4_*`, `simd_f32x8_*`, `simd_u32x4_*`, `simd_u32x8_*`) across RSP geometry transforms, audio mixing, VI framebuffer extraction, and SHA-1 verification, lowering natively to AVX2 / SSE2 / NEON / scalar under `gamepkg build --optimized`.
- **No original game data included**: players supply their own **Blast Corps (U) (V1.1) [!].z64** (`.z64`, `.v64`, `.n64`, or `.zip`, SHA-1 `483f7161aea39de8b45c9fbc70a2c3883c4dea8c`).
- **No GamePKG modifications required**: runs directly on stock GamePKG 0.4.2+.

## Controls & Hotkeys

### Port Hotkeys
| Shortcut | Action |
|---|---|
| `` ` `` (Backtick) | Toggle live stats overlay (FPS, frame time, triangles, resolution, audio rate; persisted) |
| `Alt + Enter` | Toggle fullscreen (suppresses N64 Start while Alt is held) |
| `Alt + F4` | Clean immediate exit (flushes EEPROM & Controller Pak saves) |

### Keyboard & Controller (Gamepad 0)
| N64 Control | Keyboard | Controller (Gamepad 0) |
|---|---|---|
| Analog Stick | Arrow Keys / `W A S D` | Left Analog Stick (proportional) |
| A | `Z` / `Space` | A (South) |
| B | `X` / `Shift` | B (East) / X (West) |
| Z | `C` / `F` / `Ctrl` | Y (North) / Left Trigger / Right Trigger |
| Start | `Enter` (without Alt) | Start |
| L / R | `Q` or `[` / `E` or `]` | LB / RB |
| C-Buttons | `I` / `K` / `J` / `L` | Right Analog Stick |
| D-Pad | Numpad `8` / `2` / `4` / `6` | D-Pad |

## Launch Options & Window Scaling

Configured via `[launch_options]` in `blast-corps/manifest.toml` and GamePKG CLI flags:
- `--render-scale 1..4` (default: `2` = 2x internal resolution `640x480`; supports up to 4x `1280x960`)
- `--fullscreen` / `--windowed`
- `--aspect-ratio 4:3` (default) or `16:9`
- `--antialiasing off|fxaa|smaa`

The window is independently resizable and scales cleanly from the internal render while preserving aspect ratio.

## Build, Verify & Run with GamePKG

```powershell
# Pack with a creator signing key (use the key matching creator-identity.json for releases)
gamepkg pack blast-corps -o blastcorps.gamepkg --key <creator.key>
gamepkg verify blastcorps.gamepkg
gamepkg install blastcorps.gamepkg --trust-creator
gamepkg build com.sirdorksalot.blastcorps --optimized
gamepkg run com.sirdorksalot.blastcorps --rom "Blast Corps (U) (V1.1) [!].zip" --render-scale 2
```

## Offline Dev Verification & Tests

```powershell
# Run unit & integration test suite (ROM normalization, SHA-1, hotkeys, gamepad, window scaling, overlay, live ROM boot)
cargo test --manifest-path dev/Cargo.toml --release

# Regenerate static VR4300 Rust modules from local Blast Corps (U) (V1.1) ROM
rustc -O dev/src/bin/recompiler.rs -o dev/target/recompiler.exe
./dev/target/recompiler.exe ".local/rom/Blast Corps (U) (V1.1) [!].z64" "blast-corps/source/src/recomp"
```

## Repository Notes

- Keep supplied ROMs (`.local/rom/`), private keys, and `.gamepkg` artifacts out of Git.
- `creator-identity.json` and `migration.json` record publisher identity and repository provenance.
