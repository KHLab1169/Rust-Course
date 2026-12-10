fn main() {
    // (1) fails: a was moved into b. Fixed by printing b:
    let a = String::from("x");
    let b = a;
    println!("{b}");

    // (2) compiles: clone makes a separate copy
    let c = String::from("x");
    let d = c.clone();
    println!("{c} {d}");

    // (3) compiles: i32 is Copy
    let n = 3;
    let m = n;
    println!("{n} {m}");
}