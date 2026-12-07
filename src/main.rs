/*
    Copyright (c) 2026 tobyd25

    This Source Code Form is subject to the terms of the Mozilla Public
    License, v. 2.0. If a copy of the MPL was not distributed with this
    file, You can obtain one at https://mozilla.org/MPL/2.0/.
*/

mod gameboy;
mod cpu;
mod memory;
mod ppu;
mod renderer;
mod constants;

use std::{env, fs};

use gameboy::GameBoy;
use constants::{GAMEBOY_SCREEN_WIDTH, GAMEBOY_SCREEN_HEIGHT};
use sdl2::pixels::Color;

use crate::constants::DEFAULT_WINDOW_SCALE;

const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_usage() {
    eprintln!("{NAME} {VERSION} - a Game Boy (DMG) emulator written in Rust");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("    {NAME} <ROM_PATH>");
    eprintln!("    cargo run -- <ROM_PATH>");
    eprintln!();
    eprintln!("ARGUMENTS:");
    eprintln!("    <ROM_PATH>    Path to a Game Boy ROM file (.gb)");
    eprintln!();
    eprintln!("EXAMPLE:");
    eprintln!("    cargo run -- rom.gb");
    eprintln!();
    eprintln!("No ROM path was provided.");
    eprintln!();
}

fn main() {
    let mut gb = GameBoy::new();

    let sdl_context = sdl2::init().expect("Failed to initialize SDL2.");
    let video_subsystem = sdl_context.video().expect("Failed to initialize SDL2 Video.");
    let window = video_subsystem
        .window("gb-emu", (GAMEBOY_SCREEN_WIDTH * DEFAULT_WINDOW_SCALE) as u32, (GAMEBOY_SCREEN_HEIGHT * DEFAULT_WINDOW_SCALE) as u32)
        .position_centered()
        .resizable()
        .build()
        .expect("Failed to build window.");
    
    let mut canvas = window.into_canvas().build().expect("Failed to build canvas.");
    canvas.set_logical_size(GAMEBOY_SCREEN_WIDTH as u32, GAMEBOY_SCREEN_HEIGHT as u32).expect("Failed to set logical size in canvas.");

    let mut event_pump = sdl_context.event_pump().expect("Failed to create event pump");

    match env::args().nth(1) {
        Some(path) => {
            let rom = fs::read(&path).expect("could not read ROM file");
            gb.load_rom(&rom);
            println!("Loaded {} ({} bytes)", path, rom.len());

            let mut halt_message_printed = false;

            let texture_creator = canvas.texture_creator();
            let mut texture = texture_creator.create_texture_streaming(
                // tell SDL2 its ARGB instead of RGBA to fix a byte-order mismatch between 
                // the framebuffer and the GPU
                sdl2::pixels::PixelFormatEnum::ARGB8888, 
                GAMEBOY_SCREEN_WIDTH as u32, 
                GAMEBOY_SCREEN_HEIGHT as u32
            ).expect("Failed to create texture");

            'running: loop {
                for event in event_pump.poll_iter() {
                    match event {
                        sdl2::event::Event::Quit {..} => {
                            break 'running;
                        }
                        _ => {}
                    }
                }

                if gb.cpu.halted && !halt_message_printed {
                    println!("Halted after {} cycles.", gb.cpu.cycles);
                    println!("{:#?}", gb.cpu.regs);
                    halt_message_printed = true;
                }
                gb.step();

                canvas.set_draw_color(Color::BLACK);
                canvas.clear();

                let framebuffer = gb.framebuffer();
                texture.update(None, framebuffer, (GAMEBOY_SCREEN_WIDTH * 4) as usize)
                    .expect("Failed to update texture");
                canvas.copy(&texture, None, None).expect("Failed to copy texture");

                canvas.present();
            }
        }
        None => {
            print_usage();
        }
    }
}
