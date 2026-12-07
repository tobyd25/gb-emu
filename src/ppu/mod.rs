/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

use crate::{memory::Memory, renderer::Renderer};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum PpuMode {
    OamScan,    // Mode 2: Searching for sprites to draw
    Drawing,    // Mode 3: Pushing pixels to the screen
    HBlank,     // Mode 0: Finished one line, waiting until the end of the scanline
    VBlank,     // Mode 1: Finished the whole screen, waiting until the next frame
}

pub struct Ppu {
    mode: PpuMode,
    cycle_counter: u64, // Tracks cycles within the current mode
    line_counter: u8,   // Tracks which scanline (0-153) is being processed
    last_drawing_duration: u64, // used to calculate T-cycles for mode 0
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            mode: PpuMode::VBlank,
            cycle_counter: 0,
            line_counter: 0,
            last_drawing_duration: 0,
        }
    }

    pub fn step(&mut self, memory: &Memory, renderer: &mut Renderer, cpu_cycles: u8) {
        self.cycle_counter += cpu_cycles as u64;

        loop { // Loop in case CPU instruction takes many cycles
            match self.mode {
                PpuMode::OamScan => {
                    if self.cycle_counter >= 80 {
                        self.mode = PpuMode::Drawing;
                        self.cycle_counter -= 80;
                        continue;
                    }
                }
                PpuMode::Drawing => {
                    let limit = 200; // Temporary value, 172–289 T-cycles in reality.
                    if self.cycle_counter >= limit {
                        renderer.render_line(memory, self.line_counter as usize);
                        self.last_drawing_duration = limit;
                        self.mode = PpuMode::HBlank;
                        self.cycle_counter -= limit;
                        continue;
                    }
                }
                PpuMode::HBlank => {
                    let hblank_limit = 376 - self.last_drawing_duration;
                    if self.cycle_counter >= hblank_limit {
                        self.cycle_counter -= hblank_limit;
                        self.line_counter += 1;
                        
                        if self.line_counter < 144 {
                            self.mode = PpuMode::OamScan;
                        } else {
                            self.mode = PpuMode::VBlank;
                        }
                        continue;
                    }
                }
                PpuMode::VBlank => {
                    if self.cycle_counter >= 4560 {
                        self.cycle_counter -= 4560;
                        self.line_counter = 0;
                        self.mode = PpuMode::OamScan;
                        continue;
                    }
                }
            }
            break;
        }
    }

    pub fn mode(&self) -> &PpuMode {
        &self.mode
    }
}