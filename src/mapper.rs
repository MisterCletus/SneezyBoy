//! Exact legacy builder map, not a general-purpose SNES cartridge mapper.
//! Based on Snezziboy v0.26 snezzi.c, copyright (C) 2006 bubble2k.
//! SPDX-License-Identifier: GPL-2.0-or-later

pub const PAGE_SIZE: u32 = 0x2000;
pub const ENTRY_COUNT: usize = 256 * 8;
pub const WORD_COUNT: usize = ENTRY_COUNT + 2;
pub const GBA_ROM_BASE: u32 = 0x0800_0000;
pub const MAX_LEGACY_PAYLOAD: usize = 8 * 1024 * 1024;
pub const MAX_GBA_ROM: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mapping {
    LoRom,
    HiRom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Region {
    Unmapped,
    LowRam,
    HighRam,
    Rom,
    Io,
    Sram,
}

fn region(mapping: Mapping, bank: u8, page: u8) -> Region {
    use Region::*;
    match bank {
        0x7e => LowRam,
        0x7f => HighRam,
        0x00..=0x3f | 0x80..=0xbf => match page {
            0 => LowRam,
            1 | 2 => Io,
            3 if (bank & 0x3f) >= 0x30 => Sram,
            3 => Unmapped,
            _ => Rom,
        },
        0x40..=0x6f if mapping == Mapping::LoRom && page < 4 => Unmapped,
        0x70..=0x7d if page < 4 => Sram,
        _ => Rom,
    }
}

/// Return the same 2,050 little-endian words as the legacy C builder:
/// 2,048 wrapping address deltas, SRAM mask, and physical ROM base.
pub fn legacy_map(
    mapping: Mapping,
    padded_size: usize,
    rom_offset: usize,
    sram_bytes: usize,
) -> Option<[u32; WORD_COUNT]> {
    if !(0x8000..=MAX_LEGACY_PAYLOAD).contains(&padded_size)
        || !padded_size.is_power_of_two()
        || !matches!(sram_bytes, 1 | 2048 | 4096 | 8192)
        || rom_offset % 0x10000 != 0
        || rom_offset.checked_add(padded_size)? > MAX_GBA_ROM
    {
        return None;
    }
    let base = GBA_ROM_BASE + rom_offset as u32;
    let mask = (padded_size as u32) - 1;
    let mut words = [0; WORD_COUNT];
    for (index, word) in words[..ENTRY_COUNT].iter_mut().enumerate() {
        let address = index as u32 * PAGE_SIZE;
        let target = match region(mapping, (index / 8) as u8, (index % 8) as u8) {
            Region::Unmapped => 0,
            Region::LowRam => 0x0200_0000 | (address & 0xffff),
            Region::HighRam => 0x0201_0000 | (address & 0xffff),
            Region::Io => 0x8000_0000 | (address & 0xffff),
            Region::Sram => 0x8000_6000 + (address & 0x1fff),
            Region::Rom => match mapping {
                Mapping::LoRom => {
                    base + (address & 0x7fff) + ((address >> 1) & (mask & !0x7fff))
                }
                Mapping::HiRom => base + (address & 0xffff) + (address & (mask & !0xffff)),
            },
        };
        *word = target.wrapping_sub(address);
    }
    words[ENTRY_COUNT] = sram_bytes as u32 - 1;
    words[ENTRY_COUNT + 1] = base;
    Some(words)
}

/// Mirrors macroopcode.s TranslateAddress. The returned value is a legacy
/// tagged effective address, NOT a safe pointer. Check I/O and unmapped pages
/// before accessing memory.
pub fn translate(words: &[u32; WORD_COUNT], address: u32) -> Option<u32> {
    if address > 0xff_ffff {
        return None;
    }
    Some(address.wrapping_add(words[(address / PAGE_SIZE) as usize]))
}
