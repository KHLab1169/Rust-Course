fn simple_roman(s: &str) -> u32 {
    let mut total = 0;
    for c in s.chars() {
        total += match c {
            'I' => 1,
            'V' => 50,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => 0,
        };
    }
    total
}
