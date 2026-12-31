//! Reference planar-to-packed conversion for GBA tile hardware.
//! Corresponds to the work done by charUnpack4 / charUnpack8 in coderom.s.
//! SPDX-License-Identifier: GPL-2.0-or-later
//! Portable oracle, not a replacement for the optimized native assembly.

/// Convert one 8x8 planar SNES tile into 32 packed GBA 4bpp bytes.
/// A 2bpp input is expanded into the low two bits of each pixel.
/// The left pixel occupies the low nibble.
pub fn tile4(input: &[u8]) -> Option<[u8; 32]> {
    let planes = match input.len() {
        16 => 2,
        32 => 4,
        _ => return None,
    };
    let mut out = [0; 32];
    for y in 0..8 {
        for x in 0..8 {
            let color = pixel(input, planes, x, y);
            out[y * 4 + x / 2] |= color << ((x % 2) * 4);
        }
    }
    Some(out)
}

/// Convert one SNES 8bpp tile into 64 GBA palette indices.
pub fn tile8(input: &[u8]) -> Option<[u8; 64]> {
    if input.len() != 64 {
        return None;
    }
    let mut out = [0; 64];
    for y in 0..8 {
        for x in 0..8 {
            out[y * 8 + x] = pixel(input, 8, x, y);
        }
    }
    Some(out)
}
fn pixel(input: &[u8], planes: usize, x: usize, y: usize) -> u8 {
    let mut value = 0;
    for plane in 0..planes {
        let byte = input[(plane / 2) * 16 + y * 2 + plane % 2];
        value |= ((byte >> (7 - x)) & 1) << plane;
    }
    value
}
