enum Shape {
    Circle { center: (i32, i32), r: u32 },
    Line((i32, i32), (i32, i32)),
}

fn touches_origin(s: &Shape) -> bool {
    matches!(
        s,
        Shape::Circle { center: (0, 0), .. } | Shape::Line((0, 0), _) | Shape::Line(_, (0, 0))
    )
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested() {
        assert!(touches_origin(&Shape::Line((0, 0), (9, 9))));
        assert!(!touches_origin(&Shape::Circle { center: (0, 1), r: 1 }));
    }
}
