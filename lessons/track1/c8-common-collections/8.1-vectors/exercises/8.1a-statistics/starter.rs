fn median(v: &mut [i32]) -> Option<f64> {
    todo!()
}

fn mode(v: &[i32]) -> Option<i32> {
    todo!()
}

fn main() {
    let mut data = vec![3, 7, 1, 7, 2];
    println!("median {:?}, mode {:?}", median(&mut data), mode(&data));
    println!("empty: {:?} {:?}", median(&mut Vec::new()), mode(&[]));
}
