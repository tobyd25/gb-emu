<div align="center">

# gb-emu

**A Game Boy (DMG) emulator written in Rust, built incrementally and designed to be read.**

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-early%20development-yellow.svg)](#roadmap)

[Prerequisites](#prerequisites) · [Usage](#usage) · [Controls](#controls) · [Architecture](#architecture) · [Roadmap](#roadmap)

</div>

---

## Prerequisites

| Requirement | Version | Notes |
|---|---|---|
| [Rust toolchain](https://rustup.rs/) | latest stable version recommended | Installs `rustc` and `cargo` |
| [Git](https://git-scm.com/) | any recent version | For cloning the repository |
| A Game Boy ROM (`.gb`) | n/a | Optional. A built-in demo runs without one |

## Usage

**1. Clone the repository**

```sh
git clone https://github.com/tobyd25/gb-emu.git
cd gb-emu
```

**2. Build**

```sh
cargo build --release
```

**3. Run the built-in demo** (no ROM required)

```sh
cargo run --release
```

With no arguments, the emulator prints its usage message and executes a tiny demo program (`LD A,0x0F; INC A; HALT`), then dumps the final CPU registers.

**4. Run a ROM**

```sh
cargo run --release -- path/to/game.gb
```

**5. Run the test suite**

```sh
cargo test
```

## Controls

> **Note:** joypad input and a display window are not implemented yet. The table below is the planned default mapping.

| Game Boy button | Keyboard key |
|---|---|
| D-Pad Up | `W` |
| D-Pad Down | `S` |
| D-Pad Left | `A` |
| D-Pad Right | `D` |
| A | `←` |
| B | `↓` |
| Start | `X` |
| Select | `Z` |

## Architecture

```
src/
├── main.rs          # CLI entry point and main loop
├── gameboy.rs       # Owns every component and drives them together
├── bus.rs           # Memory and address routing
└── cpu/
    ├── mod.rs       # Fetch, decode, execute
    └── registers.rs # 8-bit/16-bit registers and flags
└── ppu/
    └── mod.rs        # Ppu struct, registers, mode/timing state machine
```

- **`Cpu`** executes one instruction per `step(&mut bus)` call and returns the T-cycles it consumed.
- **`Bus`** is the only component that touches memory. Future PPU, APU, timer, and joypad registers are routed through it by address range.
- **`GameBoy`** ties everything together and will feed CPU cycle counts to the other components to keep them in sync.

## Roadmap

- [x] Project structure, memory bus, and CPU registers/flags
- [x] Fetch-decode-execute loop with a small opcode subset
- [x] CLI with usage message and demo program
- [ ] PPU (graphics) and display output
- [ ] Complete base instruction set (8-bit loads, ALU, jumps, stack)
- [ ] `0xCB`-prefixed instructions
- [ ] Interrupts and timers
- [ ] Pass Blargg's `cpu_instrs` test ROMs
- [ ] Cartridge header parsing and memory bank controllers (MBC1+)
- [ ] Joypad input
- [ ] APU (sound)

## License
 
Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.
 
## Acknowledgements
 
- [Pan Docs](https://gbdev.io/pandocs/), the definitive Game Boy technical reference
- [Game Boy opcode table](https://gbdev.io/gb-opcodes/optables/)
- Blargg's Game Boy test ROMs
