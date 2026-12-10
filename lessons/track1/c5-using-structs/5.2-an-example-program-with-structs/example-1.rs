#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area_loose(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuple(dims: (u32, u32)) -> u32 {
    dims.0 * dims.1                           // which one is the width?
}

fn area(rect: &Rectangle) -> u32 {
    rect.width * rect.height                  // reads like the problem
}

fn main() {
    let (w, h) = (30, 50);
    let rect = Rectangle { width: 30, height: 50 };
    println!("{} {} {}", area_loose(w, h), area_tuple((w, h)), area(&rect));
    println!("{rect:?}");
    println!("{rect:#?}");
}