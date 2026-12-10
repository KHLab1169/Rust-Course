fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn call_n_times(mut f: impl FnMut(), n: usize) {
    for _ in 0..n {
        f();
    }
}

fn consume(f: impl FnOnce() -> String) -> String {
    f()
}

fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |x| x + amount                          // `amount` must move in: the closure outlives this call
}

fn main() {
    let bonus = 5;
    let add_bonus = |x| x + bonus;               // captures `bonus` by shared reference
    println!("apply_twice: {}", apply_twice(add_bonus, 10));

    let mut clicks = 0;
    call_n_times(|| clicks += 1, 3);             // captures `clicks` by mutable reference
    println!("clicks: {clicks}");

    let name = String::from("Ferris");
    let greet = move || format!("hello, {name}");    // `name` moved into the closure
    println!("{}", consume(greet));

    let add10 = make_adder(10);
    println!("make_adder(10)(32) = {}", add10(32));

    let mut words = vec!["banana", "fig", "cherry"];
    let mut comparisons = 0;
    words.sort_by_key(|w| { comparisons += 1; w.len() });
    println!("{words:?} after {comparisons} key calls");
}