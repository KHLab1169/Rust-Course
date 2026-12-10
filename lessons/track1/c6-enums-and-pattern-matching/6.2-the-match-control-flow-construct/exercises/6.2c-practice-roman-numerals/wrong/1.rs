fn roman_value(c: char) -> Option<u32> {
    match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        'D' => Some(500),
        'M' => Some(1000),
        _ => None,
    }
}

fn roman_to_int(s: &str) -> Option<u32> {
    let mut ok = !s.is_empty(); // an empty string is not a numeral
    let mut total = 0;
    let mut previous = 0; // the value just to the right
    for c in s.chars().rev() {
        match roman_value(c) {
            Some(value) => {
                if value <= previous {
                    total -= value;
                } else {
                    total += value;
                }
                previous = value;
            }
            None => ok = false, // one bad character spoils the whole numeral
        }
    }
    if ok {
        Some(total)
    } else {
        None
    }
}
