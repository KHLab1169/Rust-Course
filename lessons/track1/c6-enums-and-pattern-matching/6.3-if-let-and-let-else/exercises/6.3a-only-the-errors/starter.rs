fn report(results: &[Option<&str>]) -> String {
    todo!()
}

fn main() {
    let results = [Some("ok"), None, Some("done"), None, None];
    println!("{}", report(&results));
}
