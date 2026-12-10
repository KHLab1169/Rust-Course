#[derive(Debug)]
pub struct Guess {
    value: i32,   // private: only new can create a Guess
}

impl Guess {
    pub fn new(value: i32) -> Result<Guess, String> {
        if !(1..=100).contains(&value) {
            return Err(format!("Guess value must be between 1 and 100, got {value}."));
        }
        Ok(Guess { value })
    }
    pub fn value(&self) -> i32 {
        self.value
    }
}

fn main() {
    let guess = Guess::new(50).expect("50 is between 1 and 100");
    println!("{}", guess.value());
    println!("{:?}", Guess::new(200));
}