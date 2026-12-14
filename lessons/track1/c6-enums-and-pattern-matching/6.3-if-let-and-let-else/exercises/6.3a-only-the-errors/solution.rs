fn report(results: &[Option<&str>]) -> String {
    let mut out = String::new();
    let mut missing = 0;
    for r in results {
        if let Some(v) = r {
            out.push_str(&format!("got {v}\n"));
        } else {
            missing += 1;
        }
    }
    out.push_str(&format!("{missing} missing"));
    out
}

fn main() {
    let results = [Some("ok"), None, Some("done"), None, None];
    println!("{}", report(&results));
}