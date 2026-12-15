use std::convert::TryFrom;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
enum Weekday { Mon = 1, Tue, Wed, Thu, Fri, Sat, Sun }

impl TryFrom<u8> for Weekday {
    type Error = String;
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        use Weekday::*;
        Ok(match n {
            0 => Mon, 1 => Tue, 2 => Wed, 3 => Thu, 4 => Fri, 5 => Sat, 6 => Sun,
            _ => return Err(format!("{n} is not a weekday number (1-7)")),
        })
    }
}

impl From<Weekday> for u8 {
    fn from(d: Weekday) -> u8 { d as u8 }
}

fn main() {
    let d: Result<Weekday, _> = 5u8.try_into();
    println!("{d:?} {:?}", Weekday::try_from(9));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        for n in 1..=7u8 {
            let d = Weekday::try_from(n).unwrap();
            assert_eq!(u8::from(d), n);
        }
        assert!(Weekday::try_from(0).is_err());
    }
}
