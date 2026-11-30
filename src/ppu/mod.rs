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
    cycle_counter: u32, // Tracks cycles within the current mode
    line_counter: u8,   // Tracks which scanline (0-153) is being processed
}

impl Ppu {
    pub fn new() -> Self {
        Self { 
            vram: [0; 0x2000], 
            oam: [0; 0x100],
            mode: PpuMode::VBlank,
            cycle_counter: 0,
            line_counter: 0,
        }
    }

    pub fn write_vram(&mut self, addr: u16, value: u8) {
        let offset = (addr - 0x8000) as usize;
        if offset < self.vram.len() {
            self.vram[offset] = value;
        }
        // Do nothing if address it out of range
    }
    
    pub fn write_oam(&mut self, addr: u16, value: u8) {
        let offset = (addr - 0xFE00) as usize;
        if offset < self.oam.len() {
            self.oam[offset] = value;
        }
        // Do nothing if address it out of range
    }
}