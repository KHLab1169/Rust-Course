use std::fmt;
use std::ops::Add;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Millimeters(pub u32);

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Meters(pub u32);

impl Add for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Millimeters) -> Millimeters {
        todo!()
    }
}

impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Meters) -> Millimeters {
        todo!()
    }
}

pub struct Wrapper(pub Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}
