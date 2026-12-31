# Phase 1 hardware smoke test

This test checks the new Rust packager and unchanged legacy ARM core
together. It is not a performance benchmark, not a test of a fully Rust
runtime, and not a test of commercial titles.

## Steam Deck (Desktop Mode)

1. Download the **sneezyboy-phase1-linux-x86_64** ZIP artifact from the
   successful Rust parity GitHub Actions run on PR #1.
2. Extract it to a folder, e.g. Downloads/SneezyBoy-test.
3. Put a copy of the original snezziboy-v0.26.zip in the same folder.
   Do not run the old Windows EXE.
4. Open Konsole in that folder and run:

       bash prepare-test.sh ./snezziboy-v0.26.zip

   Alternatively, pass an absolute path to the original ZIP or original
   release snezzi.gba core. The script verifies the SHA-256 of the stock
   release core, builds three files, checks headered/unheadered LoROM
   byte-for-byte equality, and saves a build log in a new results folder.
   No Rust, root access or Deck system changes required.

## Testing

- Optional reference: open smoke-lorom.sfc and smoke-hirom.sfc on the
  Deck using a SNES emulator. The expected display is repeating
  eight-pixel-wide green and magenta vertical stripes on BG1.
  No music or inputs are included in these deliberately minimal diagnostics.
- Open smoke-lorom.gba in a GBA emulator (e.g. mGBA through EmuDeck or
  RetroArch) for a preliminary check. Then open smoke-hirom.gba.
- Copy those same two .gba files to a compatible GBA flash cartridge.
  Boot on original hardware; you may use the DMG103's DS Lite in GBA mode
  as an additional test, but note which device/cart actually ran it.
- Observe whether the screen displays the expected stripes, is blank,
  freezes, or shows wrong colors/corruption. Allow at least 10 seconds
  for each. If a settings menu or message appears, record it. Reboot
  rather than changing configuration for the baseline.
- The headered LoROM is expected to be byte-identical with the first;
  hardware-test the duplicate only if the script reports a mismatch.

Record:

| Test | Device/emulator | Boot? | Stripes? | Colors / glitches / freeze |
|---|---|---|---|---|
| SNES LoROM reference (optional) | | | | |
| SNES HiROM reference (optional) | | | | |
| GBA LoROM | | | | |
| GBA HiROM | | | | |

Send build-log.txt plus a photo/video of each result. If the script fails,
send the log or terminal text; no hardware test needed yet. A blank result
does not by itself establish whether the issue is the legacy runtime or
the Rust packager. We will diagnose with a reference comparison.
