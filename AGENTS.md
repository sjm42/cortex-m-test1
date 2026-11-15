# Repository Guidelines

## Project Structure & Module Organization

This Rust 2024 project builds `no_std`, `no_main` Cortex-M firmware for STM32F103, STM32F401, STM32F411, and nRF52840 boards. Keep direct PAC register access here; the sibling `cortex-m-test2` demonstrates HALs.

- `src/main.rs` contains the entry point, peripheral setup, LED control, and delay loop, selected through Cargo features.
- `Cargo.toml` defines board features and dependencies; `rust-toolchain.toml` selects nightly Rust.
- `build.rs` selects a `memory-*.x` linker memory map and copies it into Cargo’s output directory as `memory.x`.
- `.cargo/config.toml` sets the default ARM target and linker flags.
- `build` and `flash` provide build/programming helpers; `openocd.*` and `.vscode/` contain debugging configuration.
- `target/` holds generated artifacts and is ignored. There are no dedicated tests or asset directories.

## Build, Test, and Development Commands

Install nightly Rust and the target required by your board, for example `rustup target add --toolchain nightly thumbv7em-none-eabihf`.

- `cargo build --release`: build the default `nrf52840_dongle` firmware.
- `./build b b`: build Blue Pill firmware for `thumbv7m-none-eabi`.
- `./build n b`: build Nucleo F411 firmware.
- `./build k401 b` / `./build n401 b`: build Black Pill F401CC / Nucleo F401RE firmware.
- `./build s b`: build the nRF52840 dongle with the S140 application memory layout.
- `./build k c`: run Clippy for Black Pill.
- `cargo fmt -- --check`: check Rust formatting; use `cargo fmt` to apply it.
- `./build n f`: flash a connected Nucleo F411 using `cargo-flash`.

See `README.md` for all eight selectors and memory layouts. For manual builds, pass `--no-default-features --features <board> --target <target>` and select exactly one board. Probe flashing uses SWD at 100 kHz; override with `PROBE_RS_SPEED`.

## Coding Style & Naming Conventions

Use rustfmt defaults, four-space indentation, and `snake_case` function and variable names. Keep board-specific register access behind `#[cfg(feature = "...")]`. Explain pin assignments, LED polarity, and non-obvious register settings in comments. Preserve the firmware’s `no_std` constraints.

## Testing Guidelines

The binary disables Cargo tests and benchmarks; no test framework or coverage threshold is configured. Build and lint each affected board configuration. Validate the three-pulse sequence, polarity, secondary LEDs, and clock outputs on matching hardware; record the board and observed behavior.

## Commit & Pull Request Guidelines

Recent commits use short subjects such as `cargo update`; follow that concise style with specific descriptions. Pull requests should explain the change, affected boards, commands run, and hardware results. Link relevant issues and explain memory-map or dependency changes.

## Hardware Configuration

Check chip identifiers, memory offsets, and probe settings before flashing. OpenOCD/editor files are legacy templates. Keep Markdown aligned with firmware changes; S140 support supplies a memory layout only.
