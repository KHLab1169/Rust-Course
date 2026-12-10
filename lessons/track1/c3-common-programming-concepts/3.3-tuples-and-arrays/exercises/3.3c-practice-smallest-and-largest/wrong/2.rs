fn min_max(values: [i32; 5]) -> (i32, i32) {
    let mut low = values[0];
    let mut high = values[0];
    for v in values {
        if v < low {
            low = v;
        }
        if v > high {
            high = v;
        }
    }
    (high, low)
}
