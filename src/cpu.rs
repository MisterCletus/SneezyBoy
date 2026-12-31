//! Host-testable semantics shared by a future interpreter and AOT frontend.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const C: u8 = 0x01;
pub const Z: u8 = 0x02;
pub const I: u8 = 0x04;
pub const D: u8 = 0x08;
pub const X: u8 = 0x10;
pub const M: u8 = 0x20;
pub const V: u8 = 0x40;
pub const N: u8 = 0x80;

/// Logical architectural state. Not the original ARM register packing / ABI.
/// In 8-bit accumulator mode, the upper byte of A is still preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub a: u16,
    pub x: u16,
    pub y: u16,
    pub sp: u16,
    pub direct_page: u16,
    pub pc: u16,
    pub program_bank: u8,
    pub data_bank: u8,
    pub p: u8,
    pub emulation: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            a: 0, x: 0, y: 0, sp: 0x01ff, direct_page: 0, pc: 0,
            program_bank: 0, data_bank: 0, p: I | M | X, emulation: true,
        }
    }
}
impl State {
    pub fn set_p(&mut self, p: u8) {
        self.p = if self.emulation { p | M | X } else { p };
        if self.p & X != 0 {
            self.x &= 0xff;
            self.y &= 0xff;
        }
        if self.emulation {
            self.sp = 0x0100 | (self.sp & 0xff);
        }
    }
    pub fn rep(&mut self, mask: u8) {
        self.set_p(self.p & !mask);
    }
    pub fn sep(&mut self, mask: u8) {
        self.set_p(self.p | mask);
    }
    pub fn xce(&mut self) {
        let old_carry = self.p & C != 0;
        let old_emulation = self.emulation;
        self.emulation = old_carry;
        let new_p = if old_emulation { self.p | C } else { self.p & !C };
        self.set_p(new_p);
    }
    pub fn load_a(&mut self, value: u16) {
        if self.p & M != 0 {
            self.a = (self.a & 0xff00) | (value & 0xff);
            self.set_nz(value & 0xff, 0x80);
        } else {
            self.a = value;
            self.set_nz(value, 0x8000);
        }
    }
    fn set_nz(&mut self, value: u16, sign: u16) {
        self.p &= !(N | Z);
        if value == 0 { self.p |= Z; }
        if value & sign != 0 { self.p |= N; }
    }
    pub fn decoder(&self, opcode: u8) -> crate::opcode::DecoderEntry {
        crate::opcode::decode(self.p & M != 0, self.p & X != 0, opcode)
    }
}

/// The upstream uses WDM ($42) and STP ($DB) as nonstandard idle-loop
/// annotations. Decode the embedded branch and displacement separately so
/// these must never be mistaken for architectural WDM/STP in an AOT pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdleBranch {
    pub branch_opcode: u8,
    pub displacement: i8,
}
pub fn decode_legacy_idle(opcode: u8, operand: u8) -> Option<IdleBranch> {
    let (branch_opcode, displacement) = match opcode {
        0x42 => (operand & 0xf0, (operand | 0xf0) as i8),
        0xdb => (0xd0 | ((operand & 0x80) >> 2), (operand.wrapping_shl(1) as i8) >> 1),
        _ => return None,
    };
    Some(IdleBranch { branch_opcode, displacement })
}
