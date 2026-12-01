#[derive(Debug, PartialEq, Clone, Copy)]
pub enum PpuMode {
    OamScan,    // Mode 2: Searching for sprites to draw
    Drawing,    // Mode 3: Pushing pixels to the screen
    HBlank,     // Mode 0: Finished one line, waiting until the end of the scanline
    VBlank,     // Mode 1: Finished the whole screen, waiting until the next frame
}

pub struct Ppu {
    vram: [u8; 0x2000],
    oam: [u8; 0x100],
    mode: PpuMode,
    cycle_counter: u64, // Tracks cycles within the current mode
    line_counter: u8,   // Tracks which scanline (0-153) is being processed
    last_drawing_duration: u64, // used to calculate T-cycles for mode 0
}

impl Ppu {
    pub fn new() -> Self {
        Self { 
            vram: [0; 0x2000], 
            oam: [0; 0x100],
            mode: PpuMode::VBlank,
            cycle_counter: 0,
            line_counter: 0,
            last_drawing_duration: 0,
        }
    }

    pub fn step(&mut self, cpu_cycles: u8) {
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

    pub fn read_vram(&self, addr: u16) -> u8 {
        let offset = (addr - 0x8000) as usize;
        debug_assert!(((offset as usize) < self.vram.len()), "Out of bounds VRAM read at {:04X}", addr);

        if offset < self.vram.len() {
            self.vram[offset]
        } else {
            0xFF
        }
    }

    pub fn write_vram(&mut self, addr: u16, value: u8) {
        let offset = (addr - 0x8000) as usize;
        debug_assert!(((offset as usize) < self.vram.len()), "Out of bounds VRAM write at {:04X}", addr);

        if offset < self.vram.len() {
            self.vram[offset] = value;
        }
    }
    
    pub fn read_oam(&self, addr: u16) -> u8 {
        let offset = (addr - 0xFE00) as usize;
        debug_assert!(((offset as usize) < self.oam.len()), "Out of bounds OAM read at {:04X}", addr);
        
        if offset < self.oam.len() {
            self.oam[offset]
        } else {
            0xFF
        }
    }
    
    pub fn write_oam(&mut self, addr: u16, value: u8) {
        let offset = (addr - 0xFE00) as usize;
        debug_assert!(((offset as usize) < self.oam.len()), "Out of bounds OAM write at {:04X}", addr);

        if offset < self.oam.len() {
            self.oam[offset] = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_write_vram() {
        let mut ppu = Ppu::new();
        ppu.write_vram(0x8000, 0x12);
        assert_eq!(ppu.read_vram(0x8000), 0x12);
    }

    #[test]
    fn read_write_oam() {
        let mut ppu = Ppu::new();
        ppu.write_oam(0xFE00, 0x12);
        assert_eq!(ppu.read_oam(0xFE00), 0x12);
    }
}