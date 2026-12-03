use crate::bus::Bus;
use crate::cpu::Cpu;

/// Top-level machine: owns every component and drives them together.
pub struct GameBoy {
    pub cpu: Cpu,
    pub bus: Bus,
}

impl GameBoy {
    pub fn new() -> Self {
        Self { cpu: Cpu::new(), bus: Bus::new() }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    /// Execute one CPU instruction; returns the T-cycles it took.
    pub fn step(&mut self) -> u8 {
        let cycles = self.cpu.step(&mut self.bus);
        self.bus.ppu.step(cycles);
        cycles
    }

    pub fn get_framebuffer(&self) -> &Vec<u8> {
        self.bus.ppu.get_framebuffer()
    }
}
