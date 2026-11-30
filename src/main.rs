mod bus;
mod cpu;
mod ppu;
mod gameboy;

use gameboy::GameBoy;
use std::{env, fs, process};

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

/// A tiny ROM image with a program at the post-boot entry point 0x0100:
///   LD A, 0x0F ; INC A ; HALT
fn demo_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 0x8000];
    rom[0x0100..0x0104].copy_from_slice(&[0x3E, 0x0F, 0x3C, 0x76]);
    rom
}

fn main() {
    let mut gb = GameBoy::new();

    match env::args().nth(1) {
        Some(path) => {
            let rom = fs::read(&path).expect("could not read ROM file");
            gb.load_rom(&rom);
            println!("Loaded {} ({} bytes)", path, rom.len());
        }
        None => {
            print_usage();
            gb.load_rom(&demo_rom());
        }
    }

    // The main loop: one CPU instruction per iteration.
    while !gb.cpu.halted {
        gb.step();
    }

    println!("Halted after {} cycles.", gb.cpu.cycles);
    println!("{:#?}", gb.cpu.regs);
}
