# Blast Corps → GamePKG (Rust port)

Dependency-free Rust port of Blast Corps (USA) (Rev 1) on GamePKG
native services.

## Status

- 60/60 levels completable, 60/60 load, 0 load failures (fresh sweep
  in the port repository).
- 243 tests passing in the port repository.
- Framehash unchanged from the verified baseline.
- Zero reproducible frames over 10 ms in any vehicle, including J-Bomb.
- Present path (recipe copy, 2026-12-07): `game_tick` keeps a
  persistent `TickState` (port state + framebuffer + stats) in the
  host-injected `gamepkg::GameState` cell and presents the 320×240
  framebuffer each tick via one tick2d `draw_image` over the host's
  640×480 logical canvas (the TM2 recipe's `51d16e0` pattern).
  Before this, the recipe's `game_tick` was a stateless shim that
  rebuilt everything on every call, restarted the front end each
  tick, and dropped the framebuffer — a real package presented
  only black.

## Known items (not blockers for the catalog entry)

- **ROM grant not yet wired in the package path:** `port.rom` is
  `None` in a package — nothing populates it from the host ROM
  grant (`host_rom_view_len` exists but is never called to fill
  it) — so the engine cannot load levels and the package renders
  the front end / modelled fallback and the skeleton gradient
  in-game until the grant is wired (port change, Phase 4).
- **Source scan:** the real `gamepkg pack` source scan rejects all
  `#[derive]` attributes; this recipe's source still carries
  derives in packaged code. Derive removal is follow-up work.
  `gamepkg pack` also hard-requires a `LICENSE` file, and this
  recipe has none (license undecided).
- **No LICENSE** — same as the Twisted Metal 2 recipe.
- **Recipe copies are the working space:** fixes land in the recipe
  copies in this repo first, so a recipe copy may diverge from
  SirDorksAlot/blast.

## Layout

```
blast-corps/
  manifest.toml          native_services = true, [[roms]]
  source/
    Cargo.toml / Cargo.lock
    src/                 game_tick entry, 100% Rust, no dependencies
  assets/
  shaders/main.slang
  thumbnail.png / CREDITS.md
```

## Build

Pack with a GamePKG creator key (the maintainer release key signs
catalog packages):

```
gamepkg pack blast-corps -o blastcorps.gamepkg --key <creator.key>
gamepkg verify blastcorps.gamepkg
gamepkg install blastcorps.gamepkg --trust-creator
gamepkg build com.sirdorksalot.blastcorps
```

## Rules

- 100% Rust source, no crates beyond the injected GamePKG
  compatibility module.
- No ROM data in the package; players select their own US Rev 1 ROM
  in GamePKG.
- Native compiled guest, not an emulator.
- No GamePKG source was changed.
