struct Point {
    x: i32,
    y: i32,
}

fn print_coords(&(x, y): &(i32, i32)) -> String {              // pattern in a parameter
    format!("({x}, {y})")
}

fn main() {
    let (a, b, c) = (1, "two", 3.0);                              // let destructures a tuple
    let Point { x, y: height } = Point { x: 5, y: 12 };           // and a struct
    println!("{a} {b} {c} | x={x} height={height}");
    println!("{}", print_coords(&(3, -4)));

    for (i, word) in ["alpha", "beta"].iter().enumerate() {       // for-loop pattern
        println!("{i}: {word}");
    }

    let mut stack = vec![(1, 'a'), (2, 'b')];
    while let Some((n, ch)) = stack.pop() {                        // refutable, in while let
        println!("popped {n}{ch}");
    }

    let pairs = [(1, 2), (3, 4)];
    let sums: Vec<i32> = pairs.iter().map(|&(l, r)| l + r).collect();   // closure parameter
    println!("{sums:?}");

    let config = Some("8080");
    let Some(port) = config else { return };                       // refutable with let-else
    println!("port {port}");
}