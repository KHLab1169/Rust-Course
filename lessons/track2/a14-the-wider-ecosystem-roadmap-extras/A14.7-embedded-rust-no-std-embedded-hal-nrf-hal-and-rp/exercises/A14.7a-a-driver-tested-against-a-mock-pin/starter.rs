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
        todo!()
    }

    fn set_low(&mut self) {
        todo!()
    }
}

pub struct Blinker<P: OutputPin> {
    pin: P,
    lit: bool,
}

impl<P: OutputPin> Blinker<P> {
    pub fn new(pin: P) -> Self {
        todo!()
    }

    pub fn toggle(&mut self) {
        todo!()
    }

    pub fn blink(&mut self, times: u32) {
        todo!()
    }

    pub fn is_lit(&self) -> bool {
        todo!()
    }

    pub fn release(self) -> P {
        todo!()
    }
}
