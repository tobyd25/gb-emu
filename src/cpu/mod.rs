/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

pub mod registers;
mod alu;

use crate::{cpu::{alu::alu, registers::FLAG_C}, memory::Memory};
use registers::{Registers, FLAG_H, FLAG_N, FLAG_Z};

pub struct Cpu {
    pub regs: Registers,
    pub halted: bool,
    pub cycles: u64, // total T-cycles executed
}

impl Cpu {
    pub fn new() -> Self {
        Self { regs: Registers::new(), halted: false, cycles: 0 }
    }

    /// Fetch, decode and execute one instruction.
    /// Returns the number of T-cycles it took (4 MHz clock).
    pub fn step(&mut self, memory: &mut Memory) -> u8 {
        if self.halted {
            return 4; // (interrupt wake-up comes later)
        }
        let opcode = self.fetch_byte(memory);
        let cycles = self.execute(opcode, memory);
        self.cycles += cycles as u64;
        cycles
    }

    fn fetch_byte(&mut self, memory: &Memory) -> u8 {
        let b = memory.read(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(1);
        b
    }

    fn fetch_word(&mut self, memory: &Memory) -> u16 {
        let w = memory.read16(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(2);
        w
    }

    fn execute(&mut self, opcode: u8, memory: &mut Memory) -> u8 {
        match opcode {
            0x00 => 4, // NOP
            0x01 | 0x11 | 0x21 | 0x31 => {
                let v = self.fetch_word(memory);
                match opcode {
                    0x01 => self.regs.set_bc(v),
                    0x11 => self.regs.set_de(v),
                    0x21 => self.regs.set_hl(v),
                    0x31 => self.regs.sp = v,
                    _ => {}
                }
                12
            }
            0x04 => {
                // INC B
                self.regs.b = self.inc8(self.regs.b);
                4
            }
            0x06 => {
                // LD B, d8
                self.regs.b = self.fetch_byte(memory);
                8
            }
            0x08 => {
                // LD [a16] SP
                memory.write16(self.fetch_word(memory), self.regs.sp);
                20
            }
            0x18 | 0x20 | 0x28 | 0x30 | 0x38 => {
                let v = self.fetch_byte(memory);
                self.jr(opcode, v)
            }
            0x3C => {
                // INC A
                self.regs.a = self.inc8(self.regs.a);
                4
            }
            0x3E => {
                // LD A, d8
                self.regs.a = self.fetch_byte(memory);
                8
            }
            0x76 => {
                // HALT
                self.halted = true;
                4
            }
            0x70..0xBF => {
                alu(&mut self.regs, &memory, opcode)
            }
            0xC3 => {
                // JP a16
                self.regs.pc = self.fetch_word(memory);
                16
            }
            0xE0 => {
                // LDH [a8], A
                memory.write(0xFF00 | self.fetch_byte(memory) as u16, self.regs.a);
                12
            }
            0xE2 => {
                // LDH [C], A
                memory.write(0xFF00 | self.regs.c as u16, self.regs.a);
                8
            }
            0xF0 => {
                // LDH A, [a8]
                self.regs.a = memory.read(0xFF00 | self.fetch_byte(memory) as u16);
                12
            }
            0xF2 => {
                // LDH A, [C]
                self.regs.a = memory.read(0xFF00 | self.regs.c as u16);
                8
            }
            _ => panic!(
                "Unimplemented opcode {:#04X} at PC={:#06X}",
                opcode,
                self.regs.pc.wrapping_sub(1)
            ),
        }
    }

    /// 8-bit increment with flag updates (C is unaffected).
    fn inc8(&mut self, v: u8) -> u8 {
        let result = v.wrapping_add(1);
        self.regs.set_flag(FLAG_Z, result == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, (v & 0x0F) == 0x0F);
        result
    }

    fn jr(&mut self, opcode: u8, v: u8) -> u8 {
        let mut jump: bool = false;
        match opcode {
            0x18 => jump = true,
            0x20 => jump = !self.regs.flag(FLAG_Z),
            0x28 => jump = self.regs.flag(FLAG_Z),
            0x30 => jump = !self.regs.flag(FLAG_C),
            0x38 => jump = self.regs.flag(FLAG_C),
            _ => {}
        }

        match jump {
            true => {
                self.regs.pc += v as u16;
                12
            }
            false => {
                8
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(program: &[u8]) -> (Cpu, Memory) {
        let mut memory = Memory::new();
        memory.load_rom(&vec![0; 0x0100]
            .into_iter()
            .chain(program.iter().copied())
            .collect::<Vec<u8>>());
        (Cpu::new(), memory)
    }

    #[test]
    fn ld_a_d8_and_inc_sets_half_carry() {
        let (mut cpu, mut memory) = setup(&[0x3E, 0x0F, 0x3C]);
        assert_eq!(cpu.step(&mut memory), 8);
        cpu.step(&mut memory);
        assert_eq!(cpu.regs.a, 0x10);
        assert!(cpu.regs.flag(FLAG_H));
        assert!(!cpu.regs.flag(FLAG_Z));
    }

    #[test]
    fn jp_sets_pc() {
        let (mut cpu, mut memory) = setup(&[0xC3, 0x34, 0x12]);
        cpu.step(&mut memory);
        assert_eq!(cpu.regs.pc, 0x1234);
    }
}
