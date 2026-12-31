//! Behavioral port of R2140..R2143 and W2140..W2143 from codeiwram_io.s.
//! Copyright (C) 2006 bubble2k. SPDX-License-Identifier: GPL-2.0-or-later
//! This is the original fake handshake, not an SPC700 or audio emulator.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegacyApu {
    counter: u16,
    phase: u8,
}
impl Default for LegacyApu {
    fn default() -> Self {
        Self { counter: 0, phase: 6 }
    }
}
impl LegacyApu {
    /// A is the full logical 16-bit 65816 accumulator, including hidden B.
    /// All four ports read through the same rotating legacy response sequence.
    pub fn read(&mut self, accumulator: u16) -> u8 {
        self.phase = if self.phase == 0 { 6 } else { self.phase - 1 };
        match self.phase {
            0 => 0,
            1 => (accumulator >> 8) as u8,
            2 => accumulator as u8,
            3 => 0xbb,
            4 => 0xaa,
            5 => {
                let value = self.counter as u8;
                self.counter = self.counter.wrapping_add(1);
                value
            }
            6 => (self.counter >> 8) as u8,
            _ => unreachable!(),
        }
    }

    pub fn write(&mut self, port: u8, value: u8) -> bool {
        match port {
            0 | 2 => self.counter = (self.counter & 0xff00) | u16::from(value),
            1 | 3 => self.counter = (self.counter & 0x00ff) | (u16::from(value) << 8),
            _ => return false,
        }
        true
    }
}
