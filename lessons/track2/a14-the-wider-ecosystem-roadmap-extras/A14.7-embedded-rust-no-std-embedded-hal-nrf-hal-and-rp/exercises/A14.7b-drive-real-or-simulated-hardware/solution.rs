// src/main.rs on a Raspberry Pi
use blinker::{Blinker, OutputPin};

struct PiPin(rppal::gpio::OutputPin);

impl OutputPin for PiPin {
    fn set_high(&mut self) {
        self.0.set_high();
    }
    fn set_low(&mut self) {
        self.0.set_low();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pin = rppal::gpio::Gpio::new()?.get(23)?.into_output();
    let mut blinker = Blinker::new(PiPin(pin));
    blinker.blink(5); // add a delay between toggles in toggle() or here for a visible blink
    Ok(())
}