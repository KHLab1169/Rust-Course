pub trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
}

#[derive(Default)]
pub struct MockPin {
    pub log: Vec<&'static str>,
}

impl OutputPin for MockPin {
    fn set_high(&mut self) {
        self.log.push("high");
    }

    fn set_low(&mut self) {
        self.log.push("low");
    }
}

pub struct Blinker<P: OutputPin> {
    pin: P,
    lit: bool,
}

impl<P: OutputPin> Blinker<P> {
    pub fn new(mut pin: P) -> Self {
        pin.set_low();
        Blinker { pin, lit: false }
    }

    pub fn toggle(&mut self) {
        if self.lit {
            self.pin.set_low();
        } else {
            self.pin.set_high();
        }
        self.lit = !self.lit;
    }

    pub fn blink(&mut self, times: u32) {
        for _ in 0..times * 2 {
            self.toggle();
        }
    }

    pub fn is_lit(&self) -> bool {
        self.lit
    }

    pub fn release(self) -> P {
        self.pin
    }
}