fn main() {
    let results = [Some("ok"), None, Some("done"), None, None];
    let mut missing = 0;
    for r in results {
        if let Some(v) = r {
            println!("got {v}");
        } else {
            missing += 1;
        }
    }
    println!("{missing} missing");
}