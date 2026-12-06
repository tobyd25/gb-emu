/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

use crate::{memory::Memory};

const SCREEN_W: usize = 160;
const SCREEN_H: usize = 144;

const TILEDATA_START: usize = 0x8000;
const TILEMAP_START: usize = 0x9800;

const COLOR_CHANNELS: usize = 4;

// Index 0 = lightest, 3 = darkest (RGBA)
const DMG_PALETTE: [[u8; COLOR_CHANNELS]; 4] = [
    [0xE0, 0xF8, 0xD0, 0xFF],
    [0x88, 0xC0, 0x70, 0xFF],
    [0x34, 0x68, 0x56, 0xFF],
    [0x08, 0x18, 0x20, 0xFF],
];

pub struct Renderer {
    framebuffer: Vec<u8>,
}

impl Renderer {
    pub fn new() -> Renderer {
        Self {
            framebuffer: vec![0xFF; SCREEN_W * SCREEN_H * COLOR_CHANNELS]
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
    fn read_tile_row(&self, memory: &Memory, tile_id: u8, row: u8) -> u16 {
        debug_assert!(row < 8, "Tile row {} does not exist.", row);
        let tile_id_addr = TILEDATA_START + (tile_id as usize * 16);
        let tile_row_addr = tile_id_addr + (row * 2) as usize;         // Each tile row is 2 bytes
        let tile_row_lo = memory.read(tile_row_addr as u16);
        let tile_row_hi = memory.read(tile_row_addr as u16 + 1);
    
        u16::from_be_bytes([tile_row_lo, tile_row_hi])
    }
    
    pub fn render_line(&mut self, memory: &Memory, y: usize) {
        debug_assert!(y < SCREEN_H, "Attempted to draw outside of screen on scanline {}.", y);
        if y >= SCREEN_H {
            return;
        }
    
        let tile_per_row = SCREEN_W / 8;
    
        for x in 0..tile_per_row {
            let tile_id_addr = TILEMAP_START + (y / 8) * 32 + x;
            let tile_id = memory.read(tile_id_addr as u16);
            
            let tile_data = self.read_tile_row(memory, tile_id, (y % 8) as u8);
    
            for (i, pixel_color) in self.tile_row_color(tile_data).iter().enumerate() {
                self.write_color_pixel(x * 8 + i, y, *pixel_color);
            }
        }
    }
    
    pub fn get_framebuffer(&self) -> &Vec<u8> {
        &self.framebuffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_row_color0() {
        let renderer = Renderer::new();
        let color = renderer.tile_row_color(0);

        for i in 0..8 {
            assert_eq!(color[i], 0)
        }
    }

    #[test]
    fn tile_row_color1() {
        let renderer = Renderer::new();
        let color = renderer.tile_row_color(0xFF00);

        for i in 0..8 {
            assert_eq!(color[i], 1)
        }
    }

    #[test]
    fn tile_row_color3() {
        let renderer = Renderer::new();
        let color = renderer.tile_row_color(0xFFFF);

        for i in 0..8 {
            assert_eq!(color[i], 3)
        }
    }

    #[test]
    fn write_color_0() {
        let mut renderer = Renderer::new();
        renderer.write_color_pixel(0, 0, 0);
        for i in 0..4 {
            assert_eq!(renderer.framebuffer[i], DMG_PALETTE[0][i])
        }
    }
    
    #[test]
    fn write_color_1() {
        let mut renderer = Renderer::new();
        let x = 10;
        let y = 5;
        let color = 1;
        let pixel_idx = y * SCREEN_W + x;

        renderer.write_color_pixel(x, y, color);
        for i in 0..4 {
            assert_eq!(renderer.framebuffer[pixel_idx*4 + i], DMG_PALETTE[1][i])
        }
    }

    #[test]
    fn read_row_1() {
        let tile_id = 1;
        let row = 1;

        let mut memory = Memory::new();

        memory.write(TILEDATA_START as u16 + tile_id * 16 + row * 2, 0x12);     // tile low bits
        memory.write(TILEDATA_START as u16 + tile_id * 16 + row * 2 + 1, 0x34);     // tile high bits

        let renderer = Renderer::new();
        let row = renderer.read_tile_row(&memory, tile_id as u8, row as u8);

        assert_eq!(row, 0x1234)
    }

    fn pixel(renderer: &Renderer, x: usize, y: usize) -> [u8; 4] {
        let i = (y * SCREEN_W + x) * 4;
        renderer.framebuffer[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn empty_vram_renders_palette_color_zero_everywhere() {
        let memory = Memory::new();
        let mut renderer = Renderer::new();
        renderer.render_line(&memory, 0 as usize);
        for x in 0..SCREEN_W {
            assert_eq!(
                pixel(&renderer, x, 0),
                DMG_PALETTE[0],
                "pixel at location (x: {x}, y: 0) is not palette color 0"
            );
        }
    }
}
