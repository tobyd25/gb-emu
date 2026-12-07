/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

use crate::memory::Memory;
use crate::cpu::Cpu;
use crate::ppu::{Ppu, PpuMode};
use crate::renderer::Renderer;

/// Top-level machine: owns every component and drives them together.
pub struct GameBoy {
    pub cpu: Cpu,
    pub memory: Memory,
    pub ppu: Ppu,
    pub renderer: Renderer,
}

impl GameBoy {
    pub fn new() -> GameBoy {
        Self { 
            cpu: Cpu::new(), 
            memory: Memory::new(),
            ppu: Ppu::new(),
            renderer: Renderer::new(),
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.memory.load_rom(rom);
    }

    /// Execute one CPU instruction; returns the T-cycles it took.
    pub fn step(&mut self) -> u8 {
        let cycles = self.cpu.step(&mut self.memory);
        self.ppu.step(&self.memory, &mut self.renderer, cycles);
        cycles
    }

    pub fn framebuffer(&self) -> &Vec<u8> {
        self.renderer.get_framebuffer()
    }

    pub fn frame_ready(&self) -> bool {
        self.ppu.mode() == &PpuMode::VBlank
    }
}
