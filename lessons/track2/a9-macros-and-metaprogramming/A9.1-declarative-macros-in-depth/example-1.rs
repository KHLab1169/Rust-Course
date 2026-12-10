use std::str::FromStr;

macro_rules! string_enum {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        $vis enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn as_str(&self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }
        }

        impl FromStr for $name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                match s {
                    $($text => Ok($name::$variant),)+
                    other => Err(format!("unknown {}: {other:?}", stringify!($name))),
                }
            }
        }
    };
}

string_enum! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Priority {
        Low => "low",
        Normal => "normal",
        Urgent => "urgent",
    }
}

macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = max_of!($($rest),+);            // recursion
        if first > rest { first } else { rest }
    }};
}

fn main() {
    println!("{:?}", Priority::ALL.iter().map(|p| p.as_str()).collect::<Vec<_>>());
    println!("{:?} {:?}", "urgent".parse::<Priority>(), "meh".parse::<Priority>());
    println!("max: {}", max_of!(3, 17, 8, 12));
    let first = "the caller's variable";
    let m = max_of!(1, 2);                          // the macro's own `first` doesn't clash
    println!("{first} is untouched; max_of!(1, 2) = {m}");
}