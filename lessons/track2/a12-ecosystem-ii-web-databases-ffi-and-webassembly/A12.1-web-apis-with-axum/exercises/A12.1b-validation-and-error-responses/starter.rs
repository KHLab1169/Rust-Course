#[derive(Debug, PartialEq)]
pub enum ApiError {
    Validation(String),
}

impl ApiError {
    pub fn status(&self) -> u16 {
        todo!()
    }
}

pub fn validate(text: &str) -> Result<(), ApiError> {
    todo!()
}

fn main() {
    for text in ["buy milk", "  "] {
        match validate(text) {
            Ok(()) => println!("{text:?} is fine"),
            Err(e) => println!("{text:?} gets {}: {e:?}", e.status()),
        }
    }
}
