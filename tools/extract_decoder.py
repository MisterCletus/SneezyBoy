#!/usr/bin/env python3
"""Regenerate Rust metadata from the four upstream decoder tables."""
from pathlib import Path
import re
import sys

src = Path(sys.argv[1]).read_text()
out = Path(sys.argv[2])
head = """//! Original decoder target symbols; analysis metadata, not executed code.
//! Derived from codeiwram_cpu.s, copyright (C) 2006 bubble2k.
//! SPDX-License-Identifier: GPL-2.0-or-later
#![allow(clippy::redundant_static_lifetimes)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecoderEntry {
    pub handler: &'static str,
    pub address_handler: &'static str,
}
/// Index by (M flag, X flag) then opcode. True means 8-bit.
pub fn decode(m: bool, x: bool, opcode: u8) -> DecoderEntry {
    TABLES[(m as usize) * 2 + x as usize][opcode as usize]
}
pub static TABLES: [[DecoderEntry; 256]; 4] = [
"""
for mx in ("0x0", "0x1", "1x0", "1x1"):
    marker = f"m{mx}Decoder:"
    section = src.split(marker, 1)[1]
    rows = []
    for line in section.splitlines():
        if len(rows) == 512:
            break
        if line.lstrip().startswith(".long"):
            rows.extend(s.strip() for s in line.split(".long", 1)[1].split("@")[0].split(","))
    assert len(rows) == 512 and all(re.fullmatch(r"[A-Za-z0-9_]+", s) for s in rows), mx
    head += "    [\n"
    for i in range(0, 512, 2):
        head += f'        DecoderEntry {{ handler: "{rows[i]}", address_handler: "{rows[i+1]}" }},\n'
    head += "    ],\n"
out.write_text(head + "];\n")
