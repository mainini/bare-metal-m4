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
```

Flash `main.uf2` as usual.

## Rust Version

Requires target "thumbv7em-none-eabihf" and crate "cargo-binutils" (install
using rustup and cargo).

```
cd rust
cargo build --release
cargo objcopy --release -- -O binary target/thumbv7em-none-eabihf/release/main.bin
uf2conv.py -f 0xADA52840 --base 0x26000 \
  --output target/thumbv7em-none-eabihf/release/main.uf2 \
  target/thumbv7em-none-eabihf/release/main.bin
```

Flash `target/thumbv7em-none-eabihf/release/main.uf2` as usual.
