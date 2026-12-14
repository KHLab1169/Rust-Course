fn fib(n: u32) -> u64 {
    let (mut a, mut b) = (0u32, 1u32);
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a as u64
}

fn main() {
    println!("fib(10) = {}", fib(10));
    println!("fib(50) = {}", fib(50));
}
