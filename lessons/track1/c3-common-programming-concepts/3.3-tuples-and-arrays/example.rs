fn main() {
    let point: (i32, f64, char) = (500, 6.4, 'x');
    let (a, b, c) = point;              // destructuring
    println!("{a} {b} {c} / first again: {}", point.0);

    let months = ["Jan", "Feb", "Mar"];
    let zeros = [0; 5];                 // five zeros
    println!("{} has {} items; zeros = {:?}", months[0], months.len(), zeros);
}