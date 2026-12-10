fn main() {
    let v = vec![1, 2, 3];
    let i = 99;
    if i >= v.len() {
        // A clearer message than the automatic one
        panic!("index {i} is out of range for a list of {} items", v.len());
    }
    println!("{}", v[i]);
}