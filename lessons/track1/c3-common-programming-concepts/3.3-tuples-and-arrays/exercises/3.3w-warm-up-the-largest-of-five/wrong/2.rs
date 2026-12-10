fn largest(values: [i32; 5]) -> i32 {
    let mut best = values[0]; // start with a real reading, not 0
    for v in values {
        if v < best {
            best = v;
        }
    }
    best
}
