/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

pub const FLAG_Z: u8 = 0b1000_0000; // zero
pub const FLAG_N: u8 = 0b0100_0000; // subtract
pub const FLAG_H: u8 = 0b0010_0000; // half-carry
pub const FLAG_C: u8 = 0b0001_0000; // carry

#[derive(Debug, Clone, Copy)]
pub struct Registers {
    pub a: u8,
    pub f: u8, // only the upper 4 bits are used (flags)
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
}

impl Registers {
    /// Values the DMG boot ROM leaves behind
    pub fn new() -> Self {
        Self {
            a: 0x01, f: 0xB0, b: 0x00, c: 0x13,
            d: 0x00, e: 0xD8, h: 0x01, l: 0x4D,
            sp: 0xFFFE, pc: 0x0100,
        }
    }

    pub fn af(&self) -> u16 { u16::from_be_bytes([self.a, self.f]) }
    pub fn bc(&self) -> u16 { u16::from_be_bytes([self.b, self.c]) }
    pub fn de(&self) -> u16 { u16::from_be_bytes([self.d, self.e]) }
    pub fn hl(&self) -> u16 { u16::from_be_bytes([self.h, self.l]) }

    pub fn set_af(&mut self, v: u16) {
        let [a, f] = v.to_be_bytes();
        self.a = a;
        self.f = f & 0xF0; // lower nibble of F is always 0
    }
    pub fn set_bc(&mut self, v: u16) { [self.b, self.c] = v.to_be_bytes(); }
    pub fn set_de(&mut self, v: u16) { [self.d, self.e] = v.to_be_bytes(); }
    pub fn set_hl(&mut self, v: u16) { [self.h, self.l] = v.to_be_bytes(); }

    pub fn flag(&self, mask: u8) -> bool { self.f & mask != 0 }

    pub fn set_flag(&mut self, mask: u8, on: bool) {
        if on { self.f |= mask } else { self.f &= !mask }
    }
}
