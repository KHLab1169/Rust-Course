#[derive(Debug)]
enum Cell {
    Int(i64),
    Text(String),
    Empty,
}

fn main() {
    let mut scores: Vec<u32> = Vec::new();
    for s in [72, 95, 88] {
        scores.push(s);
    }
    scores.extend([61, 100]);
    println!("{scores:?}, len {}", scores.len());
    println!("third: {}, get(10): {:?}, last: {:?}", scores[2], scores.get(10), scores.last());

    for s in &mut scores {
        *s = (*s + 5).min(100);                      // curve every score, capped at 100
    }
    scores.sort();
    scores.reverse();                                // largest first
    println!("curved and sorted: {scores:?}");
    while let Some(lowest) = scores.pop() {
        if lowest >= 90 {
            scores.push(lowest);
            break;
        }
        println!("removed {lowest}");
    }
    println!("kept: {scores:?}");

    let row = vec![Cell::Int(42), Cell::Text(String::from("total")), Cell::Empty];
    for cell in &row {
        print!("{cell:?}  ");
    }
    println!();
}