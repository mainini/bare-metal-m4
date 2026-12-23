# Bare Metal Application for nRF52840 (Cortex-M4)

Bare metal examples in C and Rust for the [Adafruit CLUE](https://www.adafruit.com/clue) board.
Used for teaching in the *BTI2013 Embedded Systems with Rust* course at [BFH](https://www.bfh.ch/).

Inspired by:
* https://interrupt.memfault.com/blog/zero-to-main-1
* https://interrupt.memfault.com/blog/how-to-write-linker-scripts-for-firmware
* https://interrupt.memfault.com/blog/zero-to-main-rust-1

## C Version

Requires GNU Arm Embedded Toolchain (Debian: "gcc-arm-none-eabi").

```
cd c
make
```

Then, flash `main.uf2` as usual.

## Rust Version

Requires target "thumbv7em-none-eabihf" and crate "cargo-binutils" (install
using rustup and cargo).

```
cd rust
make
```

Then, flash `target/thumbv7em-none-eabihf/release/main.uf2` as usual.
