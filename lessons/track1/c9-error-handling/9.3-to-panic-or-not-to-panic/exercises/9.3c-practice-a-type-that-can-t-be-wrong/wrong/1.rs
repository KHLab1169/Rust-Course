pub struct Percentage(u8);

impl Percentage {
    pub fn new(value: i32) -> Result<Percentage, String> {
        if (0..100).contains(&value) {
            Ok(Percentage(value as u8))
        } else {
            Err(format!("{value} is not between 0 and 100"))
        }
    }

    pub fn value(&self) -> u8 {
        self.0
    }

    pub fn of(&self, amount: f64) -> f64 {
        amount * f64::from(self.0) / 100.0
    }
}
