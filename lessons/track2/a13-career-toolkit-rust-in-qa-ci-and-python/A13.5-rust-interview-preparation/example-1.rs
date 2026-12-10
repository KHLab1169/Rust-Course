fn take(v: Vec<i32>) -> usize {
    v.len()
} // v is dropped here

fn borrow(v: &[i32]) -> usize {
    v.len()
}

fn main() {
    let a = vec![1, 2, 3];
    let n = borrow(&a); // a is lent out and still usable afterwards
    println!("borrowed: {n}, a still has {} items", a.len());
    let m = take(a); // a moves into take; using a after this won't compile
    println!("moved: {m}");
    let b = vec![4, 5];
    let c = b.clone(); // an explicit deep copy: both are usable
    println!("cloned: {:?} and {:?}", b, c);
}