fn main() {
    let s1 = String::from("hello");   // s1 owns heap memory
    let s2 = s1;                       // ownership moves to s2
    // println!("{s1}");               // error: borrow of moved value
    let s3 = s2.clone();               // a real copy of the heap data
    println!("{s2} {s3}");

    let a = 5;
    let b = a;                         // integers are Copy: both stay valid
    println!("{a} {b}");
}                                      // s3, then s2 are dropped here