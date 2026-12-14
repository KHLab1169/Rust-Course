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
        todo!()
    }
}

impl Describe for Car {
    fn describe(&self) -> String {
        todo!()
    }
}

impl Describe for i32 {
    fn describe(&self) -> String {
        todo!()
    }
}

fn print_description(item: &impl Describe) {
    todo!()
}

fn describe_twice(x: &impl Describe) -> String {
    todo!()
}

fn main() {
    let d = Dog { name: String::from("Rex") };
    let c = Car { model: String::from("Civic"), year: 2019 };
    print_description(&d);
    print_description(&c);
    print_description(&42);
    println!("{}", describe_twice(&7));
}
