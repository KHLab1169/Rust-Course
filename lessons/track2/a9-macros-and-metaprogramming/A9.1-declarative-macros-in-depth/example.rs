macro_rules! string_enum {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        $vis enum $name { $($variant),+ }

        impl $name {
            pub fn as_str(&self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
            pub fn parse(s: &str) -> Option<Self> {
                match s { $($text => Some(Self::$variant),)+ _ => None }
            }
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
        }
    };
}

string_enum! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Severity { Low => "low", Medium => "medium", High => "high", Critical => "critical" }
}

fn main() {
    println!("{:?} {}", Severity::parse("high"), Severity::Critical.as_str());
    println!("{} levels: {:?}", Severity::ALL.len(), Severity::ALL);
}