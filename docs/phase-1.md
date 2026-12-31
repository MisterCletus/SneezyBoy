# Phase 1 conversion ledger — 2026-12-31

## Provenance

Upstream: Snezziboy v0.26, bubble2k, GPL v2 or later. User-supplied
snezziboy-v0.26.zip SHA-256:
e4e781db0cf36d185c55a9f03dd4e015f0ac405050b3d86085f79387535f39c6.
Upstream project: https://sourceforge.net/projects/snezziboy/

The original binary is an input, not distributed here. Its release
snezzi.gba SHA-256:
6bc72b01df7f77ece7e40c05ebcf8e26fd5570031292995b5bfefc772f5da409.
Original debug core SHA-256:
c5debd794aaf7b1ea0b63740150bc524a4e3dd46d226c725ee2c6fc60ec1f4eb.

| Original | Role | Port state |
|---|---|---|
| snezzi.c | Desktop core + ROM packager, CRC, map, patches | Rust host builder, deliberate safety differences below |
| core.s / lnkscript.txt | GBA bootstrap, linker and memory layout | Keep intact initially |
| macroopcode.s | CPU register packing, addressing/ALU/dispatch macros | CPU state reference and idle annotations started |
| codeiwram_cpu.s | Four decoder tables, scanline skipping | All 1,024 handler pairs extracted, not executable Rust |
| codeiwram_io.s | I/O, DMA, HDMA, APU, PPU register handlers | Fake APU read/write behavior isolated; remaining I/O not ported |
| coderom.s / vramxlate.s | Rendering, tile remap, generated conversion tables | Portable planar-to-packed tile conversion reference; rendering not ported |
| snezzidebugger (C#) | Host debug UI | Not started |

## Legacy binary ABI

Stock release core: 907,216 bytes; SMEMMAP0 at 866,816 (0xD3A00),
IWRAM start 875,264, end 907,200, span 31,936 bytes. Its original
32 KiB IWRAM budget minus 512 bytes leaves only 320 bytes of headroom.
The core is padded and the SNES payload starts at 0xE0000. The 2,050
little-endian words immediately after SMEMMAP0 are 2,048 8 KiB page
deltas, SRAM mask, then physical payload base. Preserve wrapping arithmetic.
I/O and SRAM use tagged pseudo-addresses; never dereference as raw pointers.
The release and debug core have different marker offsets: scan markers,
don't hardcode positions.

## Parity vs improvements

- CRC32 over original payload, not over the 512-byte copier header.
- Mapping arithmetic matches original formmemorymap (including coarse legacy
  behavior, which is not an accurate general SNES map). Upstream C uses
  signed arithmetic; Rust explicitly wraps u32. C oracle compiled on the
  local host with GCC -fwrapv and emitted all 8,200 bytes in little endian.
  Five CRC32 fingerprints asserted by the Rust tests:
  LoROM 32KiB / 1 byte SRAM: 5BC7523A; LoROM 4MiB / 2KiB: 66D68663;
  HiROM 64KiB / 4KiB: 5491DFD7; HiROM 8MiB / 8KiB: BAC91E50;
  LoROM 8MiB / 8KiB: 30C3C59E. These are C-derived expectations,
  not proof of passed Rust tests until CI runs.
- Legacy header heuristic counted zero bytes; new auto detection uses
  32KiB size residue, with explicit present/absent override. Internal
  header detection preserves original HiROM checksum-pair preference;
  it is not a full checksum or cartridge-mapping detector.
- Zero-fill otherwise undefined padding; reject oversized payload, invalid
  SRAM capacity, malformed/out-of-bounds patches, ambiguous/invalid marker
  locations, and marked S-DD1 cartridges instead of producing a deceptive
  output. This is not guaranteed byte identical for padding.
- The original patches WDM ($42) and STP ($DB) to skip scanlines during
  idle loops. This is a legacy extension, not architectural 65816
  behavior. An AOT frontend must distinguish patched vs untouched ROMs.
- Full SPC700/DSP emulation is absent. The legacy fake-port response may
  avoid some hangs but does not generate sound.

## Particularly relevant to Tsar Ocean

The expanded 12 MiB image is larger than the original builder's implicit
8 MiB ceiling (last power of two after the 4 MiB loop). The original
builder could silently truncate it. Even removing the ceiling will not
solve mapping: LoROM's legacy mapping uses a shifted 24-bit address;
the original S-DD1 needs its bank-select and DMA decompression semantics.
A de-compressed image may instead have a specific extended mapping scheme;
inspect header, bank layout, reset vectors and actual CPU traces before
designing a mapper. Do not assume ordinary LoROM/HiROM or add a size flag.
No game assets, ROMs, or game-specific implementation are included here.

The next candidate optimization is to preserve the original 8KiB-page
translation cache and four M/X-specialized decode tables, while adding
a host-readable control-flow/width analysis graph. Bank-relative targets,
dynamic jumps, writes to RAM, and runtime mode changes require a fallback.
Measure direct dispatch and generated blocks before replacing hot assembly.

The original GBA code already keeps SNES registers in ARM registers and a
translated PC, uses a DMA-copied data-bank map cache and a separate direct-
page cache. Rendering converts SNES planar tiles and tries to reuse GBA
tile/sprite hardware, rather than rendering every pixel in software.
Do not casually replace these with heap allocation, a large instruction
enum, or a host-style framebuffer. Keep the Rust reference pure, then
benchmark a no_std device core with an ARM/Thumb linker layout, explicit
WRAM memory budgets, and differential tests on synthetic ROMs.

## Next milestone

1. Verify the host build and comparably pack an original v0.26 core plus a
   freely redistributable synthetic/homebrew test ROM; compare with legacy.
2. Make a traceable 65816 CPU interpreter in Rust, one opcode/addressing
   family at a time; use test vectors for M/X/E modes, decimal math, bank
   wrapping, IRQ/NMI, stack, block transfers and cycles.
3. Replace the stub APU only after profiling. Port DMA and PPU access with
   trace-based tests; distinguish partial HDMA from correct behavior.
4. Cross-compile the reference to ARM7TDMI (ARMv4T, no OS/heap); preserve
   bootstrap/IRQ and hot assembly until size and cycle budgets establish
   which routines can be replaced. Nothing here claims an ARM build yet.
5. Capture traces and investigate extended mapper/S-DD1 as independent
   projects, with reversible experiments and no ROM distribution.

Recreate decoder metadata:
    python3 tools/extract_decoder.py path/to/codeiwram_cpu.s src/opcode.rs
