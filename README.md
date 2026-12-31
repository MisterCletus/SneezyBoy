# SneezyBoy

An incremental Rust port of **Snezziboy v0.26** (bubble2k, 2006), targeting
actual Game Boy Advance hardware. GPL-2.0-or-later; see COPYING.

**Phase 1 is not a playable all-Rust emulator.** The Rust host-side builder
uses a local copy of the unchanged legacy ARM core; portable Rust components
provide a reference for the eventual native runtime and recompilation work.
Nothing here bundles a commercial game or any game assets.

## Try the host build

Install stable Rust on a development machine (not required on the GBA).
Commands below assume a locally supplied ROM and the original Snezziboy
v0.26 distribution. Extract the official archive's emulator/bin directory
into local/ (or supply the paths explicitly).

    cargo test
    cargo check --no-default-features --lib
    cargo run --release -- inspect local/homebrew.sfc
    cargo run --release -- build local/homebrew.sfc --core local/snezzi.gba --out local/test.gba

Optional: --dat local/snezzi.dat opts in to the user's compatibility patch
table. Patches are selected by CRC32 of the unheadered input. The default
does not patch anything. The tool never overwrites an existing output.

Flash the resulting .gba with a compatible cartridge, or test in mGBA first.
No claim of successful GBA hardware boot is made yet. Note the original core
has numerous compatibility and graphical limits and no real SNES audio.

## What is Rust now?

- The ROM builder (header detection, CRC32, CRC-addressed patch loading,
  deterministic padding, two legacy mapper layouts and core-marker injection).
- The legacy memory map, with 2,048 page deltas and the two trailer words.
- The 1,024 decoder pairs for the four M/X combinations, generated from the
  original assembly. This is analysis metadata, not a running interpreter.
- Architectural CPU width/mode transitions, accumulator load semantics,
  and decoding of legacy idle-loop annotations.
- The old fake APU handshake's rotating port responses
  (not an SPC700 emulator), and portable planar tile conversion oracles.

See [the technical notes](docs/phase-1.md) for the conversion ledger,
C-oracle fixtures, findings, and the next steps for GBA runtime work.
