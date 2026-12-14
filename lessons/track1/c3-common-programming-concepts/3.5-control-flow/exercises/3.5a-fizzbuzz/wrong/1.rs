fn fizzbuzz(n: i32) -> String {
    if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else if n % 15 == 0 {
        String::from("FizzBuzz")
    } else {
        format!("{n}")
    }
}

fn main() {
    for i in 1..=30 {
        println!("{}", fizzbuzz(i));
    }
}
