fn report(results: &[Option<&str>]) -> String {
    let mut out = String::new();
    let mut missing = 0;
    for r in results {
        if let Some(v) = r {
            missing += 1;
        } else {
            out.push_str("got nothing\n");
        }
    }
    out.push_str(&format!("{missing} missing"));
    out
}

fn main() {
    let results = [Some("ok"), None, Some("done"), None, None];
    println!("{}", report(&results));
}
