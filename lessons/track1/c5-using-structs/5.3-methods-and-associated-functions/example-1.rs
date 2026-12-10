#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn square(size: u32) -> Self {
        Self::new(size, size)
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle::square(side)
    }
}

fn main() {
    let mut big = Rectangle::new(30, 50);
    let small = Rectangle::square(10);
    println!("areas {} and {}; big holds small? {}", big.area(), small.area(), big.can_hold(&small));
    big.scale(2);
    println!("after scaling: {big:?}, area {}", big.area());
    let sq = small.into_square();
    println!("{sq:?}");
}