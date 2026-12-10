#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percent(u8);                              // private field: only `new` can build one

#[derive(Debug, PartialEq)]
pub enum PercentError {
    TooLarge(u32),
    NotANumber(String),
}

impl Percent {
    pub fn new(value: u32) -> Result<Percent, PercentError> {
        if value > 100 {
            return Err(PercentError::TooLarge(value));
        }
        Ok(Percent(value as u8))
    }

    pub fn parse(text: &str) -> Result<Percent, PercentError> {
        let n = match text.trim().trim_end_matches('%').parse::<u32>() {
            Ok(n) => n,
            Err(_) => return Err(PercentError::NotANumber(text.to_string())),
        };
        Percent::new(n)
    }

    pub fn of(self, amount: f64) -> f64 {
        amount * self.0 as f64 / 100.0               // no check needed: always 0..=100
    }
}

fn main() {
    for input in ["15%", "100", "250", "lots"] {
        match Percent::parse(input) {
            Ok(p) => println!("{input:>5} -> {p:?}; tip on 84.50 = {:.2}", p.of(84.50)),
            Err(e) => println!("{input:>5} -> rejected: {e:?}"),
        }
    }
    let localhost: std::net::IpAddr = "127.0.0.1".parse().expect("hard-coded address is valid");
    println!("{localhost}");
}