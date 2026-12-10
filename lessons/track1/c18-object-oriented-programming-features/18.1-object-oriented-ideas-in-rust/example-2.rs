trait Describe {
    fn name(&self) -> String;
    fn legs(&self) -> u32;
    fn describe(&self) -> String {                 // shared implementation
        format!("{} walks on {} legs", self.name(), self.legs())
    }
}

struct Dog;
struct Bird {
    species: &'static str,
}

impl Describe for Dog {
    fn name(&self) -> String { "a dog".into() }
    fn legs(&self) -> u32 { 4 }
}

impl Describe for Bird {
    fn name(&self) -> String { format!("a {}", self.species) }
    fn legs(&self) -> u32 { 2 }
    fn describe(&self) -> String {                 // "override"
        format!("{} hops on {} legs and can fly", self.name(), self.legs())
    }
}

struct Pet<A: Describe> {                          // composition: a Pet has an animal
    nickname: &'static str,
    animal: A,
}

fn main() {
    println!("{}", Dog.describe());
    println!("{}", Bird { species: "robin" }.describe());
    let rex = Pet { nickname: "Rex", animal: Dog };
    println!("{}: {}", rex.nickname, rex.animal.describe());
}