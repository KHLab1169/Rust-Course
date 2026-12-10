# A driver tested against a mock pin

Embedded Rust drivers are written against traits (embedded-hal's OutputPin, for example), so the same code runs on an nRF board, a Raspberry Pi with rppal, or a test double. Write a blinker driver and test it with a mock.

Specification:
- trait OutputPin { fn set_high(&mut self); fn set_low(&mut self); } is given (a simplified embedded-hal).
- MockPin records calls in a public log: Vec<&'static str> ("high" or "low").
- Blinker<P: OutputPin> owns a pin and a lit: bool. Blinker::new(pin) sets the pin low. toggle(&mut self) switches the pin and lit. blink(&mut self, times) toggles 2 * times, ending where it started.
- release(self) -> P gives the pin back so the test can read its log.

Examples:
- Blinker::new(MockPin::default()) then blink(2) leaves the log low, high, low, high, low

Edge cases: blink(0) changes nothing after new.

## Hints

- Blinker is generic over P: OutputPin, so it never knows whether the pin is real.
- new needs mut pin to call set_low before storing it.
- release(self) moves the pin out, ending the Blinker.

## Explanation

Programming against embedded-hal traits is what lets one driver crate support hundreds of chips, and it is also what makes drivers testable on your laptop: the mock records exactly what the hardware would have seen. embedded-hal-mock offers ready-made mocks for real projects.
