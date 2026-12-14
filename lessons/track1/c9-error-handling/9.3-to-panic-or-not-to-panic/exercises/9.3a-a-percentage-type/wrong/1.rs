mod money {
    #[derive(Debug)]
    pub struct Percentage(u8);

    impl Percentage {
        pub fn new(v: u8) -> Result<Percentage, String> {
            if v >= 100 {
                Err(format!("{v} is more than 100%"))
            } else {
                Ok(Percentage(v))
            }
        }

        pub fn of(&self, amount: f64) -> f64 {
            amount * self.0 as f64 / 100.0
        }
    }
}

use money::Percentage;

fn main() {
    let tip = Percentage::new(15).unwrap();
    println!("15% of 80 = {}", tip.of(80.0));
    println!("{:?}", Percentage::new(150));
}
