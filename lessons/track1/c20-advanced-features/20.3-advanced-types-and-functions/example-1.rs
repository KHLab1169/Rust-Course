use std::fmt::Debug;

type Thunk = Box<dyn Fn(i32) -> i32 + Send + 'static>;
type Kilometers = u32;

fn parse_all(inputs: &[&str]) -> Vec<u32> {
    let mut out = Vec::new();
    for s in inputs {
        let n: u32 = match s.parse() {
            Ok(n) => n,
            Err(_) => continue,                   // `continue` has type `!`, so it fits as a u32
        };
        out.push(n);
    }
    out
}

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn double(x: i32) -> i32 {
    x * 2
}

fn make_op(kind: &str) -> Thunk {
    match kind {
        "add" => Box::new(|x| x + 10),
        "square" => Box::new(|x| x * x),
        _ => Box::new(|x| x),
    }
}

fn show<T: Debug + ?Sized>(value: &T) -> String {      // accepts str and [T] behind a reference
    format!("{value:?}")
}

fn main() {
    let trip: Kilometers = 42;
    let distance: u32 = trip + 8;                       // an alias is the same type
    println!("distance {distance}");
    println!("{:?}", parse_all(&["10", "x", "30", "4o", "50"]));
    println!("{} {}", apply(double, 21), apply(|x| x - 1, 1));
    let names: Vec<String> = vec![1, 2, 3].into_iter().map(|n: i32| n.to_string()).collect();
    println!("{names:?}, via fn pointer: {:?}", [1, 2, 3].map(double));
    let ops: Vec<Thunk> = ["add", "square", "other"].iter().map(|k| make_op(k)).collect();
    println!("{:?}", ops.iter().map(|op| op(5)).collect::<Vec<_>>());
    println!("{} {}", show("a str"), show(&[1, 2, 3][..]));
}