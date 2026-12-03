const SCREEN_W: usize = 160;
const SCREEN_H: usize = 144;
const TILEDATA_START: usize = 0x8000;
const TILEMAP_START: usize = 0x9800;

const VRAM_SIZE: usize = 0x2000;
const OAM_SIZE: usize = 0xA0;

const COLOR_CHANNELS: usize = 4;

// Index 0 = lightest, 3 = darkest (RGBA)
const DMG_PALETTE: [[u8; COLOR_CHANNELS]; 4] = [
    [0xE0, 0xF8, 0xD0, 0xFF],
    [0x88, 0xC0, 0x70, 0xFF],
    [0x34, 0x68, 0x56, 0xFF],
    [0x08, 0x18, 0x20, 0xFF],
];

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum PpuMode {
    OamScan,    // Mode 2: Searching for sprites to draw
    Drawing,    // Mode 3: Pushing pixels to the screen
    HBlank,     // Mode 0: Finished one line, waiting until the end of the scanline
    VBlank,     // Mode 1: Finished the whole screen, waiting until the next frame
}

pub struct Ppu {
    vram: [u8; VRAM_SIZE], // 0x8000-9FFF
    oam: [u8; OAM_SIZE],   // 0xFE00-FE9F
    mode: PpuMode,
    cycle_counter: u64, // Tracks cycles within the current mode
    line_counter: u8,   // Tracks which scanline (0-153) is being processed
    last_drawing_duration: u64, // used to calculate T-cycles for mode 0
    
    framebuffer: Vec<u8>,
}

impl Ppu {
    pub fn new() -> Self {
        Self { 
            vram: [0; VRAM_SIZE], 
            oam: [0; OAM_SIZE],
            mode: PpuMode::VBlank,
            cycle_counter: 0,
            line_counter: 0,
            last_drawing_duration: 0,
            
            framebuffer: vec![0xFF; SCREEN_W * SCREEN_H * COLOR_CHANNELS],
        }
    }

    /// Takes the data of a tile row and returns an array of 8 palette colors for each pixel.
    fn tile_row_color(&self, tile_row: u16) -> [u8; 8] {
        // Color indexes stored in a u16 with low byte and then high byte
        let [lo_byte, hi_byte] = tile_row.to_be_bytes();

        let mut res = [0; 8];
        for bit_idx in 0..8 {
            let lo_bit = (lo_byte >> bit_idx) & 1;
            let hi_bit = (hi_byte >> bit_idx) & 1;
            let pixel_color_idx = hi_bit * 2 + lo_bit;
            
            res[7 - bit_idx] = pixel_color_idx;
        }
        res
    }

    fn write_color_pixel(&mut self, x: usize, y: usize, palette_color: u8) {
        let pixel_idx = y * SCREEN_W + x;
        let buffer_idx = pixel_idx * COLOR_CHANNELS; // 4 channels in ARGB

        for (i, channel_value) in DMG_PALETTE[palette_color as usize].iter().enumerate() {
            self.framebuffer[buffer_idx + i] = *channel_value;
        }
    }

    /// Returns the tile row data as stored in VRAM
    fn read_tile_row(&self, tile_id: u8, row: u8) -> u16 {
        debug_assert!(row < 8, "Tile row {} does not exist.", row);
        let tile_id_addr = TILEDATA_START + (tile_id as usize * 16);
        let tile_row_addr = tile_id_addr + (row * 2) as usize;         // Each tile row is 2 bytes
        let tile_row_lo = self.read_vram(tile_row_addr as u16);
        let tile_row_hi = self.read_vram(tile_row_addr as u16 + 1);

        u16::from_be_bytes([tile_row_lo, tile_row_hi])
    }

    fn render_line(&mut self, y: usize) {
        debug_assert!(y < SCREEN_H, "Attempted to draw outside of screen on scanline {}.", y);
        if y >= SCREEN_H {
            return;
        }

        let tile_per_row = SCREEN_W / 8;

        for x in 0..tile_per_row {
            let tile_id_addr = TILEMAP_START + (y / 8) * 32 + x;
            let tile_id = self.read_vram(tile_id_addr as u16);
            
            let tile_data = self.read_tile_row(tile_id, (y % 8) as u8);

            for (i, pixel_color) in self.tile_row_color(tile_data).iter().enumerate() {
                self.write_color_pixel(x * 8 + i, y, *pixel_color);
            }
        }
    }

    pub fn get_framebuffer(&self) -> &Vec<u8> {
        &self.framebuffer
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
                        self.render_line(self.line_counter as usize);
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

    #[test]
    fn tile_row_color0() {
        let ppu = Ppu::new();
        let color = ppu.tile_row_color(0);

        for i in 0..8 {
            assert_eq!(color[i], 0)
        }
    }

    #[test]
    fn tile_row_color1() {
        let ppu = Ppu::new();
        let color = ppu.tile_row_color(0xFF00);

        for i in 0..8 {
            assert_eq!(color[i], 1)
        }
    }

    #[test]
    fn tile_row_color3() {
        let ppu = Ppu::new();
        let color = ppu.tile_row_color(0xFFFF);

        for i in 0..8 {
            assert_eq!(color[i], 3)
        }
    }

    #[test]
    fn write_color_0() {
        let mut ppu = Ppu::new();
        ppu.write_color_pixel(0, 0, 0);
        for i in 0..4 {
            assert_eq!(ppu.framebuffer[i], DMG_PALETTE[0][i])
        }
    }
    
    #[test]
    fn write_color_1() {
        let mut ppu = Ppu::new();
        let x = 10;
        let y = 5;
        let color = 1;
        let pixel_idx = y * SCREEN_W + x;

        ppu.write_color_pixel(x, y, color);
        for i in 0..4 {
            assert_eq!(ppu.framebuffer[pixel_idx*4 + i], DMG_PALETTE[1][i])
        }
    }

    #[test]
    fn read_row_1() {
        let mut ppu = Ppu::new();

        let tile_id = 1;
        let row = 1;

        ppu.vram[tile_id * 16 + row * 2] = 0x12;     // tile low bits
        ppu.vram[tile_id * 16 + row * 2 + 1] = 0x34;     // tile high bits

        let row = ppu.read_tile_row(tile_id as u8, row as u8);

        assert_eq!(row, 0x1234)
    }

    fn pixel(ppu: &Ppu, x: usize, y: usize) -> [u8; 4] {
        let i = (y * SCREEN_W + x) * 4;
        ppu.framebuffer[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn empty_vram_renders_palette_color_zero_everywhere() {
        let mut ppu = Ppu::new();
        ppu.render_line(0 as usize);
        for x in 0..SCREEN_W {
            assert_eq!(
                pixel(&ppu, x, 0),
                DMG_PALETTE[0],
                "pixel at location (x: {x}, y: 0) is not palette color 0"
            );
        }
    }
}