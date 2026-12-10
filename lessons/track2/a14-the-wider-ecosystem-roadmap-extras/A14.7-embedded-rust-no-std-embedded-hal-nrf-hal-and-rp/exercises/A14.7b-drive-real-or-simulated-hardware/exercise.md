# Drive real or simulated hardware

Run your Blinker from the previous exercise on real hardware: either a Raspberry Pi with an LED on a GPIO pin (implement your OutputPin trait for rppal's OutputPin), or a simulated board in Wokwi with an embedded-hal pin. Keep the mock-based tests passing on your laptop.

## Hints

- An adapter struct wrapping rppal::gpio::OutputPin can implement your trait in a few lines.
- Wokwi has Rust templates for ESP32 and Raspberry Pi Pico boards.
- Keep the hardware-specific code in main.rs and the Blinker in lib.rs, so cargo test runs anywhere.

## Explanation

A thin adapter is all the real hardware needs, because the driver only depends on the trait. Hardware-in-the-loop testing in industry follows the same split: most tests run against mocks in CI, and a smaller suite runs on real boards.

## Checklist

- The driver runs on a Pi or in a simulator
- The hardware adapter is a few lines implementing the trait
- The mock-based tests still pass with cargo test on your laptop
