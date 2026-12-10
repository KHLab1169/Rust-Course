// Runs on a Raspberry Pi (Linux, so std is available). Cargo.toml: rppal = "0.19"
use rppal::gpio::Gpio;
use std::error::Error;
use std::thread;
use std::time::Duration;

const LED_PIN: u8 = 23; // BCM numbering

fn main() -> Result<(), Box<dyn Error>> {
    let mut led = Gpio::new()?.get(LED_PIN)?.into_output();
    for _ in 0..5 {
        led.set_high();
        thread::sleep(Duration::from_millis(300));
        led.set_low();
        thread::sleep(Duration::from_millis(300));
    }
    Ok(())
}

// On a microcontroller (an nRF52 board, for example) there is no operating system:
//
// #![no_std]
// #![no_main]
// use cortex_m_rt::entry;
// use embedded_hal::digital::OutputPin;   // the portable trait
// use panic_halt as _;
//
// #[entry]
// fn main() -> ! {
//     let p = nrf52840_hal::pac::Peripherals::take().unwrap();
//     let port0 = nrf52840_hal::gpio::p0::Parts::new(p.P0);
//     let mut led = port0.p0_13.into_push_pull_output(nrf52840_hal::gpio::Level::High);
//     loop { led.set_low().unwrap(); /* delay */ led.set_high().unwrap(); }
// }