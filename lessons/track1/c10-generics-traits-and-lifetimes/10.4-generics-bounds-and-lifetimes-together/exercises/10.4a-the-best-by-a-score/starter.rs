trait Score {
    fn score(&self) -> u32;
}

struct Person {
    name: &'static str,
    age: u32,
}

impl Score for &str {
    fn score(&self) -> u32 {
        todo!()
    }
}

impl Score for Person {
    fn score(&self) -> u32 {
        todo!()
    }
}

fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> {
    todo!()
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
