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

use std::{env, fs};

use gameboy::GameBoy;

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
    eprintln!("No ROM path was provided; running the built-in demo program instead.");
    eprintln!();
}

fn main() {
    let mut gb = GameBoy::new();

    match env::args().nth(1) {
        Some(path) => {
            let rom = fs::read(&path).expect("could not read ROM file");
            gb.load_rom(&rom);
            println!("Loaded {} ({} bytes)", path, rom.len());

            loop {
                if gb.cpu.halted {
                    println!("Halted after {} cycles.", gb.cpu.cycles);
                    println!("{:#?}", gb.cpu.regs);
                    break;
                }
                gb.step();
            }
        }
        None => {
            print_usage();
        }
    }
}
