fn main() {
    let s1 = String::from("hello");
    let s2 = s1;                                  // move: s1 is no longer valid
    let s3 = s2.clone();                          // deep copy of the heap text
    println!("s2 = {s2}, s3 = {s3}, same heap data? {}", s2.as_ptr() == s3.as_ptr());

    let x = 5;
    let y = x;                                    // i32 is Copy: both stay usable
    println!("x = {x}, y = {y}");

    {
        let inner = String::from("inner value");
        println!("inside the block: {inner}");
    }                                             // inner is dropped here: its heap text is freed
    println!("after the block");
}