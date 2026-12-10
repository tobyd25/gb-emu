/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

use crate::{cpu::{Registers, registers::{FLAG_C, FLAG_H, FLAG_N, FLAG_Z}}, memory::Memory};

pub fn alu(regs: &mut Registers, memory: &Memory, opcode: u8) -> u8 {
    let last_3 = opcode & 0b111;
    let hl = [regs.h, regs.l];
    let value;
    match last_3 {
        0b000 => value = regs.b,
        0b001 => value = regs.c,
        0b010 => value = regs.d,
        0b011 => value = regs.e,
        0b100 => value = regs.h,
        0b101 => value = regs.l,
        0b110 => value = memory.read(u16::from_be_bytes(hl)),
        _ => value = regs.a
    }

    let bits543 = (opcode & 0b00111000) >> 3;
    match bits543 {
        0 => add(regs, value),  // 0x80-0x87
        1 => adc(regs, value),  // 0x88-0x8F
        2 => sub(regs, value),  // 0x90-0x97
        3 => sbc(regs, value),  // 0x98-0x9F
        4 => and(regs, value),  // 0xA0-0xA7
        5 => xor(regs, value),  // 0xA8-0xAF
        6 => or(regs, value),   // 0xB0-0xB7
        _ => cp(regs, value)    // 0xB8-0xBF
    }

    match opcode & 0x0F {
        0x06 => 8,
        0x0E => 8,
        _ => 4
    }
}

fn check_half_carry(a: u8, b: u8, carry: u8) -> bool {
    (a & 0x0F) + (b & 0x0F) + carry > 0x0F
}

fn check_half_borrow(a: u8, b: u8, borrow: u8) -> bool {
    // a - b - c < 0
    (a & 0x0F) < (b & 0x0F) + borrow
}

fn check_borrow(a: u8, b: u8, borrow: u8) -> bool {
    // u16 because b + borrow can also borrow
    (a as u16) < (b as u16) + (borrow as u16)
}

fn add_with_carry(regs: &mut Registers, value: u8, carry: u8) {
    let sum = regs.a as u16 + value as u16 + carry as u16;
    let res = sum as u8;
    
    regs.set_flag(FLAG_Z, res == 0);
    regs.set_flag(FLAG_N, false);
    regs.set_flag(FLAG_H, check_half_carry(regs.a, value, carry));
    regs.set_flag(FLAG_C, sum > 0xFF);

    regs.a = res;
}

fn sub_with_borrow(regs: &mut Registers, value: u8, borrow: u8) {
    let res = regs.a.wrapping_sub(value).wrapping_sub(borrow);
    
    regs.set_flag(FLAG_Z, res == 0);
    regs.set_flag(FLAG_N, true);
    regs.set_flag(FLAG_H, check_half_borrow(regs.a, value, borrow));
    regs.set_flag(FLAG_C, check_borrow(regs.a, value, borrow));

    regs.a = res;
}

fn add(regs: &mut Registers, value: u8) {
    add_with_carry(regs, value, 0);
}

fn adc(regs: &mut Registers, value: u8) {
    let carry = regs.flag(FLAG_C) as u8;
    add_with_carry(regs, value, carry);
}

fn sub(regs: &mut Registers, value: u8) {
    sub_with_borrow(regs, value, 0);
}

fn sbc(regs: &mut Registers, value: u8) {
    let carry = regs.flag(FLAG_C) as u8;
    sub_with_borrow(regs, value, carry);
}

fn and(regs: &mut Registers, value: u8) {
    regs.a = regs.a & value;

    regs.set_flag(FLAG_Z, regs.a == 0);
    regs.set_flag(FLAG_N, false);
    regs.set_flag(FLAG_H, true);
    regs.set_flag(FLAG_C, false);
}

fn xor(regs: &mut Registers, value: u8) {
    regs.a = regs.a ^ value;

    regs.set_flag(FLAG_Z, regs.a == 0);
    regs.set_flag(FLAG_N, false);
    regs.set_flag(FLAG_H, false);
    regs.set_flag(FLAG_C, false);
}

fn or(regs: &mut Registers, value: u8) {
    regs.a = regs.a | value;

    regs.set_flag(FLAG_Z, regs.a == 0);
    regs.set_flag(FLAG_N, false);
    regs.set_flag(FLAG_H, false);
    regs.set_flag(FLAG_C, false);
}

fn cp(regs: &mut Registers, value: u8) {
    let (res, carry) = regs.a.overflowing_sub(value);
    
    regs.set_flag(FLAG_Z, res == 0);
    regs.set_flag(FLAG_N, true);
    regs.set_flag(FLAG_H, check_half_borrow(regs.a, value, 0));
    regs.set_flag(FLAG_C, carry);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regs_with(a: u8) -> Registers {
        let mut regs = Registers::new();
        regs.a = a;
        regs
    }

    fn regs_with_flags(a: u8, z: bool, n: bool, h: bool, c: bool) -> Registers {
        let mut regs = regs_with(a);
        regs.f = 0;
        if z { regs.f |= FLAG_Z; }
        if n { regs.f |= FLAG_N; }
        if h { regs.f |= FLAG_H; }
        if c { regs.f |= FLAG_C; }
        regs
    }

    fn assert_flags(regs: &Registers, z: bool, n: bool, h: bool, c: bool, ctx: &str) {
        assert_eq!(regs.f & FLAG_Z != 0, z, "Z flag wrong: {ctx}");
        assert_eq!(regs.f & FLAG_N != 0, n, "N flag wrong: {ctx}");
        assert_eq!(regs.f & FLAG_H != 0, h, "H flag wrong: {ctx}");
        assert_eq!(regs.f & FLAG_C != 0, c, "C flag wrong: {ctx}");
    }

    fn write_to_reg(regs: &mut Registers, memory: &mut Memory, opcode: u8, value: u8) {
        let last_3 = opcode & 0b111;
        let hl = [regs.h, regs.l];
        match last_3 {
            0b000 => regs.b = value,
            0b001 => regs.c = value,
            0b010 => regs.d = value,
            0b011 => regs.e = value,
            0b100 => regs.h = value,
            0b101 => regs.l = value,
            0b110 => memory.write(u16::from_be_bytes(hl), value),
            _ => regs.a = value
        }
    }

    fn check(y: u8, cases: &[(u8, u8, bool, u8, bool, bool, bool, bool)]) {
        for &(a, v, carry, expected, z, n, h, c) in cases {
            let mut regs = regs_with_flags(a, false, false, false, carry);
            let mut memory = Memory::new();
            write_to_reg(&mut regs, &mut memory, y, v);
            alu(&mut regs, &memory, y);
            let ctx = format!("y={y} a={a:#04x} v={v:#04x} carry={carry}");
            assert_eq!(regs.a, expected, "wrong result: {ctx}");
            assert_flags(&regs, z, n, h, c, &ctx);
        }
    }

    #[test]
    fn add_and_adc() {
        check(0 << 3, &[
            (0x3A, 0xC6, false, 0x00, true, false, true, true), // zero, half carry, carry
            (0x0F, 0x01, false, 0x10, false, false, true, false), // half carry only
            (0x01, 0x01, false, 0x02, false, false, false, false),
        ]);
        check(1 << 3, &[
            (0xE1, 0x0F, true, 0xF1, false, false, true, false),
            (0xFF, 0x00, true, 0x00, true, false, true, true), // carry-in alone causes carry
        ]);
    }

    #[test]
    fn sub_and_sbc() {
        check(2 << 3, &[
            (0x3E, 0x3E, false, 0x00, true, true, false, false),
            (0x10, 0x01, false, 0x0F, false, true, true, false), // half borrow
            (0x00, 0x01, false, 0xFF, false, true, true, true),  // borrow
        ]);
        check(3 << 3, &[
            (0x10, 0x0F, true, 0x00, true, true, true, false),
            (0x00, 0x00, true, 0xFF, false, true, true, true),
        ]);
    }

    #[test]
    fn logic_ops() {
        check(4 << 3, &[(0xF0, 0x0F, false, 0x00, true, false, true, false)]); // and
        check(5 << 3, &[(0xFF, 0xFF, false, 0x00, true, false, false, false)]); // xor
        check(6 << 3, &[(0x0F, 0xF0, false, 0xFF, false, false, false, false)]); // or
    }

    #[test]
    fn cp_leaves_a_unchanged() {
        check(7 << 3, &[
            (0x3C, 0x2F, false, 0x3C, false, true, true, false),
            (0x3C, 0x3C, false, 0x3C, true, true, false, false),
            (0x10, 0x20, false, 0x10, false, true, false, true),
        ]);
    }

    #[test]
    fn dispatch_selects_operation_by_y() {
        // Each row exercises a different y value through alu().
        check(0 << 3, &[(0x10, 0x05, false, 0x15, false, false, false, false)]);
        check(1 << 3, &[(0x10, 0x05, true, 0x16, false, false, false, false)]);
        check(2 << 3, &[(0x10, 0x05, false, 0x0B, false, true, true, false)]);
        check(3 << 3, &[(0x10, 0x05, true, 0x0A, false, true, true, false)]);
        check(4 << 3, &[(0xF0, 0x3C, false, 0x30, false, false, true, false)]);
        check(5 << 3, &[(0xFF, 0x0F, false, 0xF0, false, false, false, false)]);
        check(6 << 3, &[(0x0F, 0xF0, false, 0xFF, false, false, false, false)]);
        check(7 << 3, &[(0x10, 0x10, false, 0x10, true, true, false, false)]);
    }
}