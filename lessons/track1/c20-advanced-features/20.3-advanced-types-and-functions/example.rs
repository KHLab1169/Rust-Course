type Thunk = Box<dyn Fn() -> String + Send + 'static>;   // alias for a long type

fn add_one(x: i32) -> i32 { x + 1 }

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 { f(arg) + f(arg) }

fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }

fn make_op(name: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match name {
        "add" => Box::new(|a, b| a + b),
        "mul" => Box::new(|a, b| a * b),
        _ => panic!("unknown op {name}"),   // panic! has the never type !
    }
}

fn generic<T: ?Sized + std::fmt::Debug>(t: &T) { println!("{t:?}"); } // accepts str too

fn main() {
    let t: Thunk = Box::new(|| String::from("lazy hello"));
    println!("{}", t());
    println!("{}", do_twice(add_one, 5));
    let list: Vec<String> = vec![1, 2, 3].iter().map(ToString::to_string).collect();
    println!("{list:?}");
    println!("{}", make_adder(10)(5));
    println!("{}", make_op("mul")(6, 7));
    generic("an unsized str");
}