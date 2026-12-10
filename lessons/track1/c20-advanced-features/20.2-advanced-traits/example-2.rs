trait Pilot {
    fn fly(&self) -> String;
}

trait Wizard {
    fn fly(&self) -> String;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) -> String { "This is your captain speaking.".into() }
}

impl Wizard for Human {
    fn fly(&self) -> String { "Up!".into() }
}

impl Human {
    fn fly(&self) -> String { "*waving arms furiously*".into() }
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String { "Spot".into() }
}

impl Animal for Dog {
    fn baby_name() -> String { "puppy".into() }
}

fn main() {
    let person = Human;
    println!("{}", person.fly());
    println!("{}", Pilot::fly(&person));
    println!("{}", Wizard::fly(&person));
    println!("{} / {}", Dog::baby_name(), <Dog as Animal>::baby_name());
}