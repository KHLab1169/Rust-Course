trait Score {
    fn score(&self) -> u32;
}

struct Person {
    name: &'static str,
    age: u32,
}

impl Score for &str {
    fn score(&self) -> u32 {
        self.len() as u32
    }
}

impl Score for Person {
    fn score(&self) -> u32 {
        self.age
    }
}

#[allow(clippy::needless_lifetimes)] // the 'a is written out to show the result borrows from items
fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> {
    let mut best: Option<&T> = None;
    for item in items {
        let better = match best {
            None => true,
            Some(b) => item.score() >= b.score(),
        };
        if better {
            best = Some(item);
        }
    }
    best
}

fn main() {
    let words = ["ox", "giraffe", "cat"];
    println!("{:?}", best(&words));
    let people = [Person { name: "Ada", age: 36 }, Person { name: "Grace", age: 85 }];
    match best(&people) {
        Some(p) => println!("{}", p.name),
        None => println!("nobody"),
    }
}
