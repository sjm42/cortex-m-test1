# cortex-m-test1

Rust 2024 bare-metal LED and clock-output demo using peripheral access crates
(PACs). This is the direct-register companion to
[cortex-m-test2](https://github.com/sjm42/cortex-m-test2), which
implements the same board examples using HALs. Both are learning references and
starting points for small firmware projects.

The firmware uses `no_std`, `no_main`, and `cortex-m-rt`. It repeats three 100 ms
LED pulses, each followed by 400 ms off, then a further 1 s pause. Nordic boards
cycle three secondary LEDs (RGB on the dongle) during the off intervals.

## Supported boards

Select exactly one board feature. The helper supplies the matching ARM target
and disables default features.

| Board | Selector | Cargo feature | Flash / RAM (KiB) | LED |
| --- | --- | --- | --- | --- |
| Blue Pill STM32F103C8 | `b` | `blue_pill` | 56 / 20 | PC13, active low |
| Black Pill STM32F401CC | `k401` | `black_pill_f401` | 256 / 64 | PC13, active low |
| Black Pill STM32F411CE | `k` | `black_pill` | 512 / 128 | PC13, active low |
| Nucleo STM32F401RE | `n401` | `nucleo_f401` | 512 / 96 | PA5, active high |
| Nucleo STM32F411RE | `n` | `nucleo_f411` | 512 / 128 | PA5, active high |
| nRF52840 dongle | `r` | `nrf52840_dongle` | 768 / 256 | P0.06, active low |
| nRF52840 development kit | `d` | `nrf52840_dk` | 768 / 256 | P0.13, active low |
| nRF52840 dongle, S140 layout | `s` | `nrf52840_dongle_sd` | 740 / 212 | P0.06, active low |

Blue Pill uses `thumbv7m-none-eabi`; all other boards use
`thumbv7em-none-eabihf`. The `stm32f103`, `stm32f401`, `stm32f411`, and
`nrf52840` features are internal selectors, not complete board configurations.
`build.rs` rejects missing/multiple board selections and mismatched Rust targets.

The default is the plain nRF52840 dongle, matching the default target in
`.cargo/config.toml`, so `cargo build --release` works without extra arguments.

Nucleo F401RE reuses the F401 PAC and Nucleo LED setup, with a separate
512 KiB flash / 96 KiB RAM map, following the
[STM32F401RE datasheet](https://www.st.com/resource/en/datasheet/stm32f401re.pdf).
Black Pill F401CC uses the smaller 256 KiB / 64 KiB map, as in test2.

## Setup and development

Use the nightly toolchain selected by `rust-toolchain.toml`:

```sh
rustup toolchain install nightly
rustup target add --toolchain nightly thumbv7m-none-eabi thumbv7em-none-eabihf
rustup component add --toolchain nightly rustfmt clippy

./build b b       # Blue Pill release build
./build k401 b    # Black Pill F401CC release build
./build n401 b    # Nucleo F401RE release build
./build s b       # S140-layout dongle release build
./build k401 c    # Clippy, treating warnings as errors
cargo fmt --all -- --check
```

Manual equivalent:

```sh
cargo build --release --no-default-features \
  --features black_pill_f401 --target thumbv7em-none-eabihf
```

ELF files are written to `target/<target>/release/cortex-m-test1`. Release
builds optimize for size with LTO and retain debug symbols. Refresh compatible
dependencies with `cargo update`; check newer direct releases with
`cargo outdated --root-deps-only` if cargo-outdated is installed.

Current direct dependencies are `cortex-m` 0.7.10, `cortex-m-rt` 0.7.7,
`panic-halt` 1.0.0, `stm32f1` / `stm32f4` 0.16.0, and
`nrf52840-pac` 0.12.2. The lockfile records exact transitive versions. The
single-core critical-section implementation supports safe PAC singleton access.

## Hardware behavior

This example keeps the reset clocks: STM32F103 runs from 8 MHz HSI,
STM32F401/F411 from 16 MHz HSI, and nRF52840 at 64 MHz. SysTick supplies delays
using those frequencies. Start STM32 firmware after a hardware reset; a custom
bootloader must restore the reset clock configuration before entering it.
Unlike test2, this project does not configure high-speed PLL clocks or need
external crystals.

- Blue Pill outputs SYSCLK (8 MHz) on PA8 (MCO).
- F401/F411 output HSI/5 on PA8 (MCO1) and SYSCLK/5 on PC9 (MCO2), both 3.2 MHz.
- Nordic dongle secondary LEDs are P0.08, P1.09, and P0.12.
- Nordic DK secondary LEDs are P0.14, P0.15, and P0.16.

## Flashing

```sh
./build k401 f                    # Probe flash via SWD at 100 kHz
PROBE_RS_SPEED=1000 ./build k f    # Request 1 MHz instead
./flash n401                     # Wrapper for ./build n401 f
./flash                          # Probe flash the default plain dongle
./build k401 d                   # Black Pill USB DFU
./build s n                      # Build, then run nrfdfu on the dongle ELF
```

Probe flashing requires `cargo-flash` and a connected probe. The explicit
`--protocol swd --speed 100` defaults match test2's Black Magic probe setup;
close competing debugger sessions first. No hardware is flashed by build or
Clippy operations. No Cargo runner is enabled.

Black Pill USB DFU requires a compatible USB bootloader or STM32 ROM DFU mode,
`cargo-binutils` (`cargo objcopy`), `llvm-tools-preview`, and `dfu-util`. The
helper writes at the linked origin `0x08000000`. Blue Pill USB DFU is disabled:
its former write address `0x08002000` disagreed with its linker map. A custom
bootloader requires a matching application linker origin. Nordic USB DFU uses
an installed `nrfdfu` tool and a compatible existing dongle bootloader.

### Nordic memory layouts

The plain dongle starts at `0x00001000`; the DK starts at `0x00000000`.
Their existing 768 KiB flash regions are retained from test2. The S140 layout
starts flash at `0x00027000` and RAM at `0x2000B000`, reserving 156 KiB flash
for the SoftDevice, 128 KiB flash for DFU, and 44 KiB RAM.

The S140 feature only changes the application memory map. It does not install
or enable the SoftDevice, configure Bluetooth, or relocate interrupts for a
running SoftDevice. Single-core interrupt masking assumes no active SoftDevice.
Preserve the bootloader/SoftDevice when choosing your programming workflow.

## Validation and layout

There is no automated firmware test suite or coverage threshold. Build and lint
every affected selector (`b k401 k n401 n r d s`), then check LED polarity,
timing, RGB/secondary sequencing, and clock outputs on actual hardware.
Compilation does not establish electrical correctness.

Hardware validation: the Black Pill STM32F401CC was successfully flashed with
`./build k401 f` over SWD at the requested 100 kHz. The observed LED behavior
matches the expected repeating three-blink sequence and 1 s pause. Clock
outputs and the other board configurations remain unverified on hardware.

- `src/main.rs`: register access, board initialization, LEDs, and the main loop.
- `Cargo.toml` / `Cargo.lock`: features and dependency versions.
- `build.rs` / `memory-*.x`: board-specific linker memory layouts.
- `build` / `flash`: Bash build, lint, and programming helpers.
- `.cargo/config.toml`: linker flags and default Rust target.
- `openocd.*` / `.vscode/`: legacy debugging templates; review before use.

## License

[MIT](LICENSE), copyright Sami J. Mäkinen.
