fn main() {
    let a = String::from("a");
    {
        let b = String::from("b");
        println!("inside: {a} and {b}");
    } // b is dropped here
    let c = String::from("c");
    println!("after: {a} and {c}");
    // println!("{b}"); // error[E0425]: cannot find value `b` in this scope
} // c is dropped first, then a: the reverse of the order they were created