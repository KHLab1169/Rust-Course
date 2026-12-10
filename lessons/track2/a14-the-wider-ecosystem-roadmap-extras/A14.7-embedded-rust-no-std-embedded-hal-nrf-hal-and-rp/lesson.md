# Embedded Rust: no_std, embedded-hal, nrf-hal and rppal

Understand embedded Rust: #![no_std] and what's left without the standard library, the embedded-hal traits that make drivers portable, chip support crates such as nrf-hal, flashing and debugging with probe-rs, and rppal for GPIO on a Raspberry Pi running Linux.

## Idea

Embedded Rust runs on two very different kinds of hardware. On a **single-board computer** such as a Raspberry Pi, you have Linux and the standard library, so a crate like **rppal** simply gives you GPIO, I2C, SPI and PWM. On a **microcontroller** (an nRF52, an STM32, an RP2040) there is no operating system: the program starts with `#![no_std]`, keeping `core` (and optionally `alloc`), and its entry point never returns.

What makes embedded Rust scale is **embedded-hal**: a set of traits such as `OutputPin`, `I2c` and `SpiBus`. Chip support crates (HALs) such as **nrf-hal** implement those traits for their hardware, and driver crates for sensors and displays are written against the traits, so one driver works on any chip. The same design makes drivers testable on your laptop against mocks (embedded-hal-mock).

Tooling completes the picture: **probe-rs** flashes and debugs boards over a debug probe, defmt gives efficient logging, and simulators such as Wokwi let you experiment without hardware.

## How

- Linux boards: rppal (Raspberry Pi) with std.
- Microcontrollers: `#![no_std]`, `#![no_main]`, a HAL crate, `cortex-m-rt` entry point, a panic handler.
- Write drivers generic over embedded-hal traits; test with mocks.
- Flash and debug: `probe-rs run`; try boards in Wokwi.

## Common mistakes

**Writing drivers against one chip's types**, so they can't be reused or tested.

**Assuming std on a microcontroller.** No heap, threads or files unless you add them.

**Testing only on hardware.** Mocks catch most logic bugs in seconds.

## Key points

- Raspberry Pi: Linux, std, rppal. Microcontrollers: no_std, a HAL, no OS.
- embedded-hal traits make drivers portable and testable.
- probe-rs to flash and debug; simulators to start without hardware.
