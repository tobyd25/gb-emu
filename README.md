> [!WARNING]
> This emulator does not work and cannot run any games yet.
<div align="center">

# gb-emu

**A Game Boy (DMG) emulator written in Rust.**

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-early%20development-yellow.svg)](#roadmap)

[Prerequisites](#prerequisites) · [Usage](#usage) · [Controls](#controls) · [Roadmap](#roadmap) · [Testing](#testing)

</div>

---

## Prerequisites

| Requirement | Version | Notes |
|---|---|---|
| [Rust toolchain](https://rustup.rs/) | latest stable version recommended | Installs `rustc` and `cargo` |
| [Git](https://git-scm.com/) | any recent version | For cloning the repository |

## Usage

**1. Clone the repository**

```sh
git clone https://github.com/tobyd25/gb-emu.git
cd gb-emu
```

**2. Build the emulator and run the built-in demo** (no ROM required)

```sh
cargo run
```

With no arguments, the emulator prints its usage message and executes a tiny demo program (`LD A,0x0F; INC A; HALT`), then dumps the final CPU registers.

**3. Run a ROM**

```sh
cargo run -- path/to/game.gb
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

## Testing

**Run the test suite:**

```sh
cargo test
```

## License
 
Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.
 
## Acknowledgements
 
- [Pan Docs](https://gbdev.io/pandocs/), the definitive Game Boy technical reference
- [Game Boy opcode table](https://gbdev.io/gb-opcodes/optables/)
- Blargg's Game Boy test ROMs
