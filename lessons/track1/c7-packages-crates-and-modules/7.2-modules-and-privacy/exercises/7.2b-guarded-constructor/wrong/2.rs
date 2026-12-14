mod user {
    pub struct Email(String);

    impl Email {
        pub fn parse(s: &str) -> Option<Email> {
            if s.contains('.') {
                Some(Email(s.to_string()))
            } else {
                None
            }
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

fn main() {
    match user::Email::parse("ada@example.com") {
        Some(e) => println!("valid: {}", e.as_str()),
        None => println!("invalid"),
    }
}
