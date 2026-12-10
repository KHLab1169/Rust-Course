# Examples for A14.7

## Worked example: Blinking an LED on a Raspberry Pi with rppal

On a Pi you have Linux and std, so rppal is just a crate. On a microcontroller, #![no_std] leaves core and (optionally) alloc, the entry point never returns, and a HAL crate like nrf-hal implements embedded-hal's traits for that chip. probe-rs flashes and debugs boards over a debug probe, and the Wokwi simulator lets you try much of this without hardware.

## Example 1: A driver generic over a pin trait

On real hardware, the only change is the pin type: an nrf-hal pin or an adapter around rppal's OutputPin. Everything the driver does can be checked in CI on a normal machine, and only a small hardware-in-the-loop suite needs a board.
