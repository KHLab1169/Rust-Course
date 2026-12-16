pub fn parse_csv_line(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).collect()
}

pub fn join(fields: &[String]) -> String {
    fields.join(",")
}

pub fn round_trips(fields: &[String]) -> bool {
    todo!()
}

pub fn counterexample() -> Vec<String> {
    todo!()
}

fn main() {
    let fields = counterexample();
    println!("{fields:?} comes back as {:?}", parse_csv_line(&join(&fields)));
}
