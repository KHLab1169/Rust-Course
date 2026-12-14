#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn next(&self) -> Light {
        match self {
            Light::Red => Light::Yellow,
            Light::Green => Light::Red,
            Light::Yellow => Light::Green,
        }
    }

    fn seconds(&self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Yellow => 4,
            Light::Green => 25,
        }
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..3 {
        println!("{light:?} for {}s", light.seconds());
        light = light.next();
    }
}
