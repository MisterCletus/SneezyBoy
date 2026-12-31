#!/usr/bin/env python3
"""Generate original, freely redistributable SNES PPU smoke programs.
No copyrighted game data or BIOS is needed.
SPDX-License-Identifier: GPL-2.0-or-later
"""
from pathlib import Path
import argparse


class Code:
    def __init__(self):
        self.data = bytearray()
        self.labels = {}
        self.fixups = []

    def emit(self, *bytes_):
        self.data.extend(bytes_)

    def label(self, name):
        assert name not in self.labels
        self.labels[name] = len(self.data)

    def branch(self, opcode, label):
        self.emit(opcode, 0)
        self.fixups.append((len(self.data) - 1, label))

    def reg(self, opcode, address):
        self.emit(opcode, address & 0xff, address >> 8)

    def lda(self, byte):
        self.emit(0xa9, byte)

    def write(self, address, byte):
        self.lda(byte)
        self.reg(0x8d, address)

    def zero(self, address):
        self.reg(0x9c, address)

    def ldx(self, word):
        self.emit(0xa2, word & 0xff, word >> 8)

    def finish(self):
        for at, label in self.fixups:
            displacement = self.labels[label] - (at + 1)
            assert -128 <= displacement <= 127
            self.data[at] = displacement & 0xff
        return self.data


def program():
    c = Code()
    # Reset with IRQ masked, native mode, 16-bit A/X/Y, D=0 and stack in bank 0.
    c.emit(0x78, 0x18, 0xfb, 0xc2, 0x38)  # SEI; CLC; XCE; REP #$38
    c.ldx(0x1fff)
    c.emit(0x9a, 0xa9, 0, 0, 0x5b, 0xe2, 0x20)  # TXS; LDA #0; TCD; SEP #$20
    c.lda(0)
    c.emit(0x48, 0xab)  # PHA; PLB (DBR = 0)
    c.write(0x2100, 0x80)  # force blank
    for reg in (0x4200, 0x420c, 0x212c, 0x212d, 0x2130, 0x2131):
        c.zero(reg)
    c.write(0x2105, 1)  # Mode 1: BG1 is 4 bpp
    c.zero(0x2107)  # BG1 map at VRAM word 0
    c.write(0x210b, 1)  # BG1 tile base VRAM word $1000
    for reg in (0x210d, 0x210d, 0x210e, 0x210e):
        c.zero(reg)
    # Palette entries: black, bright green, magenta.
    c.zero(0x2121)
    for byte in (0, 0, 0xe0, 0x03, 0x1f, 0x7c):
        c.write(0x2122, byte)
    # VRAM increment after high byte; tile base $1000.
    c.write(0x2115, 0x80)
    c.zero(0x2116)
    c.write(0x2117, 0x10)
    # Tile index 0 = all pixels color 1. Tile index 1 = color 2.
    for tile in range(2):
        c.ldx(8)
        c.label(f"planes01_{tile}")
        c.write(0x2118, 0xff if tile == 0 else 0)
        c.write(0x2119, 0xff if tile == 1 else 0)
        c.emit(0xca)  # DEX (16-bit X)
        c.branch(0xd0, f"planes01_{tile}")
        c.ldx(8)
        c.label(f"planes23_{tile}")
        c.zero(0x2118)
        c.zero(0x2119)
        c.emit(0xca)
        c.branch(0xd0, f"planes23_{tile}")
    # 32x32 map, alternating tile index per column.
    c.zero(0x2116)
    c.zero(0x2117)
    c.ldx(1024)
    c.label("map")
    c.emit(0x8a, 0x29, 1)  # TXA; AND #$01
    c.reg(0x8d, 0x2118)
    c.zero(0x2119)
    c.emit(0xca)
    c.branch(0xd0, "map")
    c.write(0x212c, 1)  # main-screen BG1
    c.write(0x2100, 0x0f)  # full brightness, no forced blank
    c.label("idle")
    c.branch(0x80, "idle")
    c.label("interrupt")
    c.emit(0x40)  # RTI, not normally reached
    return c.finish(), 0x8000 + c.labels["interrupt"]


def generate(hirom=False):
    source, interrupt = program()
    rom = bytearray([0xea] * (0x10000 if hirom else 0x8000))
    code_offset = 0x8000 if hirom else 0
    header = 0xffc0 if hirom else 0x7fc0
    rom[code_offset:code_offset + len(source)] = source
    rom[header:header + 64] = bytes(64)
    title = (b"SNEEZYBOY HI SMOKE" if hirom else b"SNEEZYBOY LO SMOKE")
    rom[header:header + 21] = title.ljust(21, b" ")
    rom[header + 21:header + 28] = bytes([0x21 if hirom else 0x20, 0, 6 if hirom else 5, 0, 1, 0, 0])
    for vector in (0x24, 0x26, 0x28, 0x2a, 0x2e, 0x34, 0x38, 0x3a, 0x3e):
        rom[header + vector:header + vector + 2] = interrupt.to_bytes(2, "little")
    rom[header + 0x3c:header + 0x3e] = (0x8000).to_bytes(2, "little")
    # Checksum pair sums to $01FE bytes regardless of checksum value.
    checksum = (sum(rom) + 0x1fe) & 0xffff
    rom[header + 28:header + 32] = (checksum ^ 0xffff).to_bytes(2, "little") + checksum.to_bytes(2, "little")
    assert sum(rom) & 0xffff == checksum
    return bytes(rom)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out_dir", type=Path)
    out = parser.parse_args().out_dir
    out.mkdir(parents=True, exist_ok=True)
    lo = generate()
    hi = generate(hirom=True)
    (out / "smoke-lorom.sfc").write_bytes(lo)
    (out / "smoke-hirom.sfc").write_bytes(hi)
    (out / "smoke-lorom-headered.smc").write_bytes(bytes(512) + lo)
