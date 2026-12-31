//! Rust replacement for the v0.26 host-side builder (snezzi.c).
//! Copyright (C) 2006 bubble2k. SPDX-License-Identifier: GPL-2.0-or-later
use crate::mapper::{legacy_map, Mapping, MAX_GBA_ROM, MAX_LEGACY_PAYLOAD, WORD_COUNT};
use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildError(pub String);
impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl Error for BuildError {}
fn fail<T>(msg: impl Into<String>) -> Result<T, BuildError> { Err(BuildError(msg.into())) }

const LO_HEADER: usize = 0x7fc0;
const HI_HEADER: usize = 0xffc0;
const MAP_MARKER: &[u8] = b"SMEMMAP0";
const IWRAM_START: &[u8] = b".IWRAMSTART";
const IWRAM_END: &[u8] = b".IWRAMEND";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopierHeader { Auto, Present, Absent }

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub copier_header: CopierHeader,
    pub mapping: Option<Mapping>,
}
impl Default for Options {
    fn default() -> Self {
        Self { copier_header: CopierHeader::Auto, mapping: None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomInfo {
    pub copier_header: bool,
    pub payload_bytes: usize,
    pub padded_bytes: Option<usize>,
    pub crc32: u32,
    pub mapping: Mapping,
    pub map_mode: u8,
    pub cartridge_type: u8,
    pub sram_code: u8,
    pub sram_bytes: Option<usize>,
    pub checksum_pair_valid: bool,
}
impl RomInfo {
    pub fn fits_legacy_builder(&self) -> bool {
        self.padded_bytes.is_some() && self.sram_bytes.is_some()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreLayout {
    pub map_offset: usize,
    pub iwram_bytes: usize,
    pub rom_offset: usize,
}
#[derive(Debug)]
pub struct BuildResult {
    pub image: Vec<u8>,
    pub info: RomInfo,
    pub layout: CoreLayout,
    pub patches: usize,
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn payload(input: &[u8], header: CopierHeader) -> Result<(&[u8], bool), BuildError> {
    // File-size convention is safer than counting zero bytes in the first
    // 512 bytes of actual program code. Explicit override handles odd dumps.
    let header = match header {
        CopierHeader::Auto => input.len() > 512 && input.len() % 0x8000 == 512,
        CopierHeader::Present => true,
        CopierHeader::Absent => false,
    };
    let bytes = if header { input.get(512..).ok_or_else(|| BuildError("missing 512-byte copier header".into()))? } else { input };
    if bytes.len() < 0x8000 { return fail("SNES payload is smaller than 32 KiB"); }
    Ok((bytes, header))
}
fn header_at(bytes: &[u8], offset: usize) -> Option<&[u8]> {
    bytes.get(offset..offset + 32)
}
fn valid_pair(header: &[u8]) -> bool {
    let a = u16::from_le_bytes([header[28], header[29]]);
    let b = u16::from_le_bytes([header[30], header[31]]);
    a ^ b == 0xffff
}
pub fn inspect(input: &[u8], opt: Options) -> Result<RomInfo, BuildError> {
    let (bytes, copier_header) = payload(input, opt.copier_header)?;
    let mapping = opt.mapping.unwrap_or_else(|| {
        // Preserve legacy HiROM preference when both checksum pairs match.
        if header_at(bytes, HI_HEADER).is_some_and(valid_pair) {
            Mapping::HiRom
        } else {
            Mapping::LoRom
        }
    });
    let offset = match mapping { Mapping::LoRom => LO_HEADER, Mapping::HiRom => HI_HEADER };
    let h = header_at(bytes, offset).ok_or_else(|| BuildError("selected SNES header is out of range".into()))?;
    let padded_bytes = bytes.len().checked_next_power_of_two()
        .filter(|&n| n <= MAX_LEGACY_PAYLOAD);
    let sram_bytes = match h[24] {
        0 => Some(1), 1 => Some(2048), 2 => Some(4096), 3 => Some(8192), _ => None,
    };
    Ok(RomInfo {
        copier_header, payload_bytes: bytes.len(), padded_bytes, crc32: crc32(bytes),
        mapping, map_mode: h[21], cartridge_type: h[22], sram_code: h[24],
        sram_bytes, checksum_pair_valid: valid_pair(h),
    })
}

fn find_unique(bytes: &[u8], marker: &[u8]) -> Result<usize, BuildError> {
    let mut hits = bytes.windows(marker.len()).enumerate().filter_map(|(i, window)| (window == marker).then_some(i));
    let i = hits.next().ok_or_else(|| BuildError(format!("missing core marker {}", String::from_utf8_lossy(marker))))?;
    if hits.next().is_some() { return fail(format!("ambiguous core marker {}", String::from_utf8_lossy(marker))); }
    Ok(i)
}
pub fn core_layout(core: &[u8]) -> Result<CoreLayout, BuildError> {
    let map_offset = find_unique(core, MAP_MARKER)? + MAP_MARKER.len();
    let start = find_unique(core, IWRAM_START)?;
    let end = find_unique(core, IWRAM_END)?;
    if start < map_offset + WORD_COUNT * 4 || end < start + IWRAM_START.len() {
        return fail("invalid memory-map or IWRAM marker order");
    }
    let iwram_bytes = end - start;
    if iwram_bytes > 32 * 1024 - 512 { return fail("legacy IWRAM image exceeds 32 KiB minus 512-byte reserve"); }
    // Match legacy's deliberate extra 4 KiB block on exact multiples,
    // then align the SNES ROM base to 64 KiB.
    let core_padded = (core.len() / 4096 + 1).checked_mul(4096)
        .ok_or_else(|| BuildError("core size overflow".into()))?;
    let rom_offset = core_padded.checked_add(65535)
        .ok_or_else(|| BuildError("core size overflow".into()))? & !65535;
    Ok(CoreLayout { map_offset, iwram_bytes, rom_offset })
}

#[derive(Debug, PartialEq, Eq)]
struct Patch { offset: usize, bytes: Vec<u8> }

fn patches_for(dat: &str, crc: u32, len: usize) -> Result<Vec<Patch>, BuildError> {
    for line in dat.lines() {
        let mut fields = line.split('|');
        let key = fields.next().unwrap_or("").trim();
        if key.len() != 8 || u32::from_str_radix(key, 16).ok() != Some(crc) { continue; }
        let body = fields.last().ok_or_else(|| BuildError("matched patch entry is missing a patch list".into()))?;
        let mut patches = Vec::new();
        for pair in body.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (addr, hex) = pair.split_once('=').ok_or_else(|| BuildError("invalid patch entry".into()))?;
            let offset = usize::from_str_radix(addr.trim(), 16).map_err(|_| BuildError("invalid hex patch address".into()))?;
            let raw = hex.trim().as_bytes();
            if raw.is_empty() || raw.len() % 2 != 0 || !raw.iter().all(u8::is_ascii_hexdigit) {
                return fail("invalid patch hex bytes");
            }
            let mut bytes = Vec::with_capacity(raw.len() / 2);
            for chunk in raw.chunks_exact(2) {
                let pair = std::str::from_utf8(chunk).map_err(|_| BuildError("invalid hex bytes".into()))?;
                bytes.push(u8::from_str_radix(pair, 16).map_err(|_| BuildError("invalid hex bytes".into()))?);
            }
            if offset.checked_add(bytes.len()).map_or(true, |end| end > len) {
                return fail(format!("patch exceeds real SNES payload at {offset:#x}"));
            }
            patches.push(Patch { offset, bytes });
        }
        return Ok(patches);
    }
    Ok(Vec::new())
}

pub fn build(core: &[u8], input: &[u8], opt: Options, dat: Option<&str>) -> Result<BuildResult, BuildError> {
    let info = inspect(input, opt)?;
    let size = info.padded_bytes.ok_or_else(|| BuildError(format!(
        "{}-byte payload exceeds legacy 8 MiB ceiling; an extended mapper is required", info.payload_bytes)))?;
    let sram = info.sram_bytes.ok_or_else(|| BuildError(format!("unsupported SRAM code {}; legacy core handles at most 8 KiB", info.sram_code)))?;
    if matches!(info.cartridge_type, 0x43 | 0x45) {
        return fail("S-DD1 cartridge marker: stock core does not implement decompression or bank registers");
    }
    let layout = core_layout(core)?;
    let words = legacy_map(info.mapping, size, layout.rom_offset, sram)
        .ok_or_else(|| BuildError("invalid legacy mapping or GBA image would exceed 32 MiB".into()))?;
    let (bytes, _) = payload(input, opt.copier_header)?;
    let patches = patches_for(dat.unwrap_or(""), info.crc32, bytes.len())?;
    let total = layout.rom_offset.checked_add(size).filter(|&n| n <= MAX_GBA_ROM)
        .ok_or_else(|| BuildError("GBA image exceeds 32 MiB".into()))?;
    // The old builder read/wrote uninitialized malloc padding. Deterministic
    // zero padding is intentional; real ROM bytes remain unmodified unless
    // user supplies a matching patch table.
    let mut image = vec![0; total];
    image[..core.len()].copy_from_slice(core);
    image[layout.rom_offset..layout.rom_offset + bytes.len()].copy_from_slice(bytes);
    for (i, word) in words.iter().enumerate() {
        let at = layout.map_offset + i * 4;
        image[at..at + 4].copy_from_slice(&word.to_le_bytes());
    }
    for patch in &patches {
        let at = layout.rom_offset + patch.offset;
        image[at..at + patch.bytes.len()].copy_from_slice(&patch.bytes);
    }
    Ok(BuildResult { image, info, layout, patches: patches.len() })
}
