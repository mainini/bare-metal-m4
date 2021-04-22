# Bare Metal Application for nRF52840 (Cortex-M4)

Inspired by:
* https://interrupt.memfault.com/blog/zero-to-main-1
* https://interrupt.memfault.com/blog/how-to-write-linker-scripts-for-firmware
* https://interrupt.memfault.com/blog/zero-to-main-rust-1

## C Version

Requires GNU Arm Embedded Toolchain (Debian: "gcc-arm-none-eabi").

```
cd c
make
tockloader flash --address 0x10000 main.bin
```

## Rust Version

Requires target "thumbv7em-none-eabihf" and crate "cargo-binutils" (install
using rustup and cargo).

```
cd rust
cargo build --release
cargo objcopy --release -- -O binary target/thumbv7em-none-eabihf/release/main.bin
tockloader flash --address 0x10000 target/thumbv7em-none-eabihf/release/main.bin
```
