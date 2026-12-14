struct Rectangle {
    width: u32,
    height: u32,
}

fn perimeter(r: &Rectangle) -> u32 {
    todo!()
}

fn is_square(r: &Rectangle) -> bool {
    todo!()
}

fn main() {
    for r in [Rectangle { width: 10, height: 10 }, Rectangle { width: 3, height: 7 }] {
        println!("{}x{}: perimeter {}, square {}", r.width, r.height, perimeter(&r), is_square(&r));
    }
}
