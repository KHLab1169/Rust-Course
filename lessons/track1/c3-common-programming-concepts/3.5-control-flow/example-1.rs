fn main() {
    let mut attempts = 0;
    let first_square_over_500 = loop {
        attempts += 1;
        if attempts * attempts > 500 {
            break attempts * attempts;
        }
    };
    println!("first square over 500: {first_square_over_500} (after {attempts} tries)");

    let grid = [[1, 3, 5], [7, 8, 9], [10, 12, 14]];
    'search: for (r, row) in grid.iter().enumerate() {
        for (c, &value) in row.iter().enumerate() {
            if value % 2 == 0 {
                println!("first even number {value} at row {r}, column {c}");
                break 'search;
            }
        }
    }

    print!("countdown:");
    for n in (1..=10).rev().step_by(3) {
        print!(" {n}"); // print! is println! without the newline
    }
    println!();
    let mut n = 27;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    println!("27 reaches 1 in {steps} steps");
}