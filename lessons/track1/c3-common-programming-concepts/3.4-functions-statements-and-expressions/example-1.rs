fn celsius_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn grade(score: u32) -> char {
    if score > 100 {
        return '?';                     // early exit for invalid input
    }
    match score {
        90..=100 => 'A',
        75..=89 => 'B',
        50..=74 => 'C',
        _ => 'F',
    }
}

fn main() {
    let boiling = celsius_to_f(100.0);
    let area = {
        let width = 3;
        let height = 4;
        width * height                   // no semicolon: this is the block's value
    };
    let label = if area > 10 { "big" } else { "small" };
    println!("{boiling}°F, area {area} ({label})");
    let letters = [grade(95), grade(80), grade(51), grade(12), grade(140)];
    println!("{letters:?}");
}