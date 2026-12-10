fn print_coordinates(&(x, y): &(i32, i32)) {   // pattern in a parameter
    println!("Current location: ({x}, {y})");
}

fn main() {
    let (a, b, c) = (1, 2, 3);                   // let with a tuple pattern
    println!("{a} {b} {c}");

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {          // while let
        print!("{top} ");
    }
    println!();

    for (index, value) in ['a', 'b'].iter().enumerate() {  // for
        println!("{value} is at index {index}");
    }

    print_coordinates(&(3, 5));

    let maybe: Option<i32> = None;
    // let Some(x) = maybe;   // error: refutable pattern in local binding
    let Some(x) = maybe else {
        println!("nothing there");
        return;
    };
    println!("{x}");
}