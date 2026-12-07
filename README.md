> [!NOTE]
> This emulator does not work and cannot run any games yet.

# gb-emu

An emulator for the Nintendo Game Boy (DMG) written in Rust.

---

## Prerequisites

- [Rust toolchain](https://rustup.rs/)
- SDL2

## Usage

**1. Clone the repository**

```sh
git clone https://github.com/tobyd25/gb-emu.git
cd gb-emu
```

**2. Build the emulator and run a ROM**

```sh
cargo run -- path/to/game.gb
```

## Controls

> [!NOTE]
> Joypad input and a display window are not implemented yet. The table below is the planned default mapping.

| Game Boy button | Keyboard key |
| --------------- | ------------ |
| D-Pad Up        | `W`          |
| D-Pad Down      | `S`          |
| D-Pad Left      | `A`          |
| D-Pad Right     | `D`          |
| A               | `←`          |
| B               | `↓`          |
| Start           | `X`          |
| Select          | `Z`          |

## Testing

**Run the test suite:**

```sh
cargo test
```

## License

Distributed under the Mozilla Public License version 2.0. See [`LICENSE`](LICENSE) for details.
