pub struct Ppu {
    vram: [u8; 0x2000],
    oam: [u8; 0x100],
}

impl Ppu {
    pub fn new() -> Self {
        Self { vram: [0; 0x2000], oam: [0; 0x100] }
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