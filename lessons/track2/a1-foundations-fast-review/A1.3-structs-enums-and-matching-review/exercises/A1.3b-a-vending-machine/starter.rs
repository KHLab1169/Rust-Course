#[derive(Debug, PartialEq)]
enum State {
    Idle,
    HasMoney(u32),
    Dispensing(String),
}

enum Event {
    InsertCoin(u32),
    Select(String, u32),
    Cancel,
}

impl State {
    fn next(self, event: Event) -> Result<State, String> {
        todo!()
    }
}

fn main() {
    let s = State::Idle.next(Event::InsertCoin(100)).unwrap();
    println!("{:?}", s.next(Event::Select("chips".into(), 150)));
}
