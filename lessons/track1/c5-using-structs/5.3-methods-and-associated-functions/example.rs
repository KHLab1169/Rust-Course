#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {         // associated function
        Self { width: size, height: size }
    }
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    fn grow(&mut self, by: u32) {
        self.width += by;
        self.height += by;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle::square(10);
    println!("area {}, holds small: {}", big.area(), big.can_hold(&small));
    big.grow(5);
    println!("{big:?}");
}