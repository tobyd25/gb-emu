/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

pub const ROM_END: u16 = 0x7FFF; // 0x0000-0x7FFF: cartridge ROM

pub struct Memory {
    memory: [u8; 0x10000],
}

impl Memory {
    pub fn new() -> Self {
        Self {
            memory: [0; 0x10000],
        }
    }

    /// Copy a ROM image into 0x0000-0x7FFF (no bank switching yet).
    pub fn load_rom(&mut self, rom: &[u8]) {
        let len = rom.len().min(ROM_END as usize + 1);
        self.memory[..len].copy_from_slice(&rom[..len]);
    }

    pub fn read(&self, addr: u16) -> u8 {
        self.memory.get(addr as usize).copied().unwrap_or(0xFF)
    }
    
    pub fn write(&mut self, addr: u16, value: u8) {
        debug_assert!(((addr as usize) < self.memory.len()), "Out of bounds write at {:04X}", addr);
        
        match addr {
            // ROM is read-only
            0x0000..=ROM_END => {}
            _ => {
                if let Some(cell) = self.memory.get_mut(addr as usize) {
                    *cell = value;
                }
                // Else do nothing
            },
        }
    }
    
    /// Game Boy is little-endian: low byte at addr, high byte at addr+1.
    pub fn read16(&self, addr: u16) -> u16 {
        let lo = self.read(addr);
        let hi = self.read(addr.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }
    
    pub fn write16(&mut self, addr: u16, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.write(addr, lo);
        self.write(addr.wrapping_add(1), hi);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_is_read_only_but_ram_is_writable() {
        let mut memory = Memory::new();
        memory.load_rom(&[0xAA]);
        memory.write(0x0000, 0xBB);
        assert_eq!(memory.read(0x0000), 0xAA);
        memory.write(0xC000, 0x42);
        assert_eq!(memory.read(0xC000), 0x42);
    }

    #[test]
    fn read16_is_little_endian() {
        let mut memory = Memory::new();
        memory.write16(0xC000, 0x1234);
        assert_eq!(memory.read(0xC000), 0x34);
        assert_eq!(memory.read16(0xC000), 0x1234);
    }
}
