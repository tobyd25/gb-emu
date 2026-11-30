mod bus;
mod cpu;
mod gameboy;

use gameboy::GameBoy;
use std::{env, fs};

fn main() {
    let mut gb = GameBoy::new();

    match env::args().nth(1) {
        Some(path) => {
            let rom = fs::read(&path).expect("could not read ROM file");
            gb.load_rom(&rom);
            println!("Loaded {} ({} bytes)", path, rom.len());
        }
        None => {
            // Tiny demo program placed at the post-boot entry point 0x0100:
            //   LD A, 0x0F ; INC A ; HALT
            println!("No ROM given, running built-in demo program.");
            let mut rom = vec![0u8; 0x8000];
            rom[0x0100..0x0104].copy_from_slice(&[0x3E, 0x0F, 0x3C, 0x76]);
            gb.load_rom(&rom);
        }
    }

    // The main loop: one CPU instruction per iteration.
    while !gb.cpu.halted {
        gb.step();
    }

    println!("Halted after {} cycles.", gb.cpu.cycles);
    println!("{:#?}", gb.cpu.regs);
}
