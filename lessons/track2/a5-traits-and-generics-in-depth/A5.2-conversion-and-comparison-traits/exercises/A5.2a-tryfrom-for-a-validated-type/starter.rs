use std::convert::TryFrom;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
enum Weekday { Mon = 1, Tue, Wed, Thu, Fri, Sat, Sun }

impl TryFrom<u8> for Weekday {
    type Error = String;
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        todo!()
    }
}

impl From<Weekday> for u8 {
    fn from(d: Weekday) -> u8 { todo!() }
}

fn main() {
    let d: Result<Weekday, _> = 5u8.try_into();
    println!("{d:?} {:?}", Weekday::try_from(9));
}
