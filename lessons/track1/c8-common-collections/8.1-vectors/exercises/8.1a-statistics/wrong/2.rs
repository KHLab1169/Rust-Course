fn median(v: &mut [i32]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort();
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid] as f64)
    } else {
        Some((v[mid - 1] + v[mid]) as f64 / 2.0)
    }
}

fn mode(v: &[i32]) -> Option<i32> {
    let mut sorted = v.to_vec(); // a sorted copy puts equal values side by side
    sorted.sort();
    let mut best_value = None;
    let mut best_count = 0;
    let mut i = 0;
    while i < sorted.len() {
        let mut j = i;
        while j < sorted.len() && sorted[j] == sorted[i] {
            j += 1;
        }
        if j - i >= best_count {
            best_count = j - i;
            best_value = Some(sorted[i]);
        }
        i = j; // jump to the next run of equal values
    }
    best_value
}

fn main() {
    let mut data = vec![3, 7, 1, 7, 2];
    println!("median {:?}, mode {:?}", median(&mut data), mode(&data));
    println!("empty: {:?} {:?}", median(&mut Vec::new()), mode(&[]));
}
