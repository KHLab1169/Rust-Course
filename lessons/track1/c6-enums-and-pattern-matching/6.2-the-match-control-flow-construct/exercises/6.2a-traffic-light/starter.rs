#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn next(&self) -> Light {
        todo!()
    }

    fn seconds(&self) -> u32 {
        todo!()
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..3 {
        println!("{light:?} for {}s", light.seconds());
        light = light.next();
    }
}
