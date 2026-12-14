trait Describe {
    fn describe(&self) -> String;
}

struct Dog {
    name: String,
}

struct Car {
    model: String,
    year: u16,
}

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("a dog called {}", self.name)
    }
}

impl Describe for Car {
    fn describe(&self) -> String {
        format!("a {} {}", self.year, self.model)
    }
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}

fn print_description(item: &impl Describe) {
    println!("{}", item.describe());
}

fn describe_twice(x: &impl Describe) -> String {
    format!("{0}, {0}", x.describe())
}

fn main() {
    let d = Dog { name: String::from("Rex") };
    let c = Car { model: String::from("Civic"), year: 2019 };
    print_description(&d);
    print_description(&c);
    print_description(&42);
    println!("{}", describe_twice(&7));
}
