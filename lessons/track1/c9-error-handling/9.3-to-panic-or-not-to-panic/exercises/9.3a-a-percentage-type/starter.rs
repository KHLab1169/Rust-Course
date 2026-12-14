mod money {
    #[derive(Debug)]
    pub struct Percentage(u8);

    impl Percentage {
        pub fn new(v: u8) -> Result<Percentage, String> {
            todo!()
        }

        pub fn of(&self, amount: f64) -> f64 {
            todo!()
        }
    }
}

use money::Percentage;

fn main() {
    let tip = Percentage::new(15).unwrap();
    println!("15% of 80 = {}", tip.of(80.0));
    println!("{:?}", Percentage::new(150));
}
