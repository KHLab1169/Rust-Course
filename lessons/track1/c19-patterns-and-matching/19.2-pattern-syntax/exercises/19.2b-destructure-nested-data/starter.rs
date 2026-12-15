enum Shape {
    Circle { center: (i32, i32), r: u32 },
    Line((i32, i32), (i32, i32)),
}

fn touches_origin(s: &Shape) -> bool {
    todo!()
}

fn main() {
    let shapes = [
        Shape::Circle { center: (0, 0), r: 3 },
        Shape::Circle { center: (1, 1), r: 3 },
        Shape::Line((5, 5), (0, 0)),
    ];
    for s in &shapes {
        println!("{}", touches_origin(s));
    }
}
