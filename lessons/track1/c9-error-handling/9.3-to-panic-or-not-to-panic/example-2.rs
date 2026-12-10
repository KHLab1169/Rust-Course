mod money {
    pub struct Percent(u8);
    impl Percent {
        pub fn new(v: u8) -> Option<Percent> {
            (v <= 100).then_some(Percent(v))
        }
    }
}

fn main() {
    let bogus = money::Percent(250);
    let _ = bogus;
}