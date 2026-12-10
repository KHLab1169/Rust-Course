trait OutputPin {
    fn set(&mut self, high: bool);
}

/// A driver that only knows the trait: it runs on any chip that implements it.
struct StatusLed<P: OutputPin> {
    pin: P,
}

impl<P: OutputPin> StatusLed<P> {
    fn show_error_code(&mut self, code: u8) {
        for _ in 0..code {
            self.pin.set(true);
            self.pin.set(false);
        }
    }
}

/// A test double that records what the hardware would have seen.
#[derive(Default)]
struct RecordingPin {
    edges: Vec<bool>,
}

impl OutputPin for RecordingPin {
    fn set(&mut self, high: bool) {
        self.edges.push(high);
    }
}

fn main() {
    let mut led = StatusLed { pin: RecordingPin::default() };
    led.show_error_code(3);
    let pulses = led.pin.edges.iter().filter(|&&h| h).count();
    println!("pulses: {pulses}, edges recorded: {}", led.pin.edges.len());
}