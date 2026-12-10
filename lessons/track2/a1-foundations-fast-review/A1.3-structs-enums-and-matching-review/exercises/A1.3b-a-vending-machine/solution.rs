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
        match (self, event) {
            (State::Idle, Event::InsertCoin(c)) => Ok(State::HasMoney(c)),
            (State::HasMoney(m), Event::InsertCoin(c)) => Ok(State::HasMoney(m + c)),
            (State::HasMoney(m), Event::Select(item, price)) if m >= price => Ok(State::Dispensing(item)),
            (State::HasMoney(m), Event::Select(_, price)) => Err(format!("need {} more", price - m)),
            (State::HasMoney(_), Event::Cancel) => Ok(State::Idle),
            (s, _) => Err(format!("event not allowed in {s:?}")),
        }
    }
}

fn main() {
    let s = State::Idle.next(Event::InsertCoin(100)).unwrap();
    println!("{:?}", s.next(Event::Select("chips".into(), 150)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys() {
        let s = State::Idle.next(Event::InsertCoin(200)).unwrap();
        assert_eq!(s.next(Event::Select("gum".into(), 150)), Ok(State::Dispensing("gum".into())));
        assert!(State::Idle.next(Event::Cancel).is_err());
    }
}