#[derive(Debug)]
struct Rectangle { width: u32, height: u32 }

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }

fn main() {
    let offset = 10;
    let add_offset = |x| x + offset;               // borrows offset
    println!("{}", apply(add_offset, 5));

    let mut list = vec![1, 2, 3];
    let mut push_four = || list.push(4);          // borrows list mutably: FnMut
    push_four();
    println!("{list:?}");

    let name = String::from("thread data");
    let consume = move || name;                   // moves name in; returns it: FnOnce
    println!("{}", consume());

    let mut rects = vec![
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
    ];
    let mut calls = 0;
    rects.sort_by_key(|r| { calls += 1; r.width });
    println!("{rects:?} after {calls} key calls");
}