//! The memory bus. Everything the CPU reads or writes goes through here,
//! so this is where APU/joypad/timer registers get routed later.

use crate::ppu::Ppu;

pub const ROM_END: u16 = 0x7FFF; // 0x0000-0x7FFF: cartridge ROM
pub const VRAM_START: u16 = 0x8000; // 0x8000-0x9FFF: video RAM (PPU later)
pub const IO_START: u16 = 0xFF00; // 0xFF00-0xFF7F: I/O registers (APU, PPU, ...)

pub struct Bus {
    memory: [u8; 0x10000],
}

impl Bus {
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
        self.memory[addr as usize]
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            // ROM is read-only
            0x0000..=ROM_END => {}
            _ => self.memory[addr as usize] = value,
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
        let mut bus = Bus::new();
        bus.load_rom(&[0xAA]);
        bus.write(0x0000, 0xBB);
        assert_eq!(bus.read(0x0000), 0xAA);
        bus.write(0xC000, 0x42);
        assert_eq!(bus.read(0xC000), 0x42);
    }

    #[test]
    fn read16_is_little_endian() {
        let mut bus = Bus::new();
        bus.write16(0xC000, 0x1234);
        assert_eq!(bus.read(0xC000), 0x34);
        assert_eq!(bus.read16(0xC000), 0x1234);
    }
}
