//! Select exactly one board and supply its linker memory map.

use std::{env, fs, path::PathBuf};

fn main() {
    let boards = [
        ("BLUE_PILL", "memory-stm32f103.x", "thumbv7m-none-eabi"),
        ("BLACK_PILL", "memory-stm32f411.x", "thumbv7em-none-eabihf"),
        (
            "BLACK_PILL_F401",
            "memory-stm32f401.x",
            "thumbv7em-none-eabihf",
        ),
        (
            "NUCLEO_F401",
            "memory-stm32f401re.x",
            "thumbv7em-none-eabihf",
        ),
        ("NUCLEO_F411", "memory-stm32f411.x", "thumbv7em-none-eabihf"),
        (
            "NRF52840_DONGLE",
            "memory-nrf52840-dongle.x",
            "thumbv7em-none-eabihf",
        ),
        (
            "NRF52840_DONGLE_SD",
            "memory-nrf52840-dongle-sd.x",
            "thumbv7em-none-eabihf",
        ),
        (
            "NRF52840_DK",
            "memory-nrf52840-dk.x",
            "thumbv7em-none-eabihf",
        ),
    ];
    let selected: Vec<_> = boards
        .iter()
        .filter(|(feature, _, _)| env::var_os(format!("CARGO_FEATURE_{feature}")).is_some())
        .collect();
    assert_eq!(
        selected.len(),
        1,
        "Select exactly one board feature; use --no-default-features --features <board>"
    );
    let (_, memory, target) = selected[0];
    assert_eq!(
        env::var("TARGET").unwrap(),
        *target,
        "Wrong Rust target for the selected board; use ./build <board> b"
    );

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy(memory, out.join("memory.x")).expect("Cannot copy board memory map");
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed={memory}");
    println!("cargo:rerun-if-changed=build.rs");
}
