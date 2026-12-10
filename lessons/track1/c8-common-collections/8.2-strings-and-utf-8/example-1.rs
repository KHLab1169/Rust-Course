fn initials(full_name: &str) -> String {
    let mut out = String::new();
    for word in full_name.split_whitespace() {
        let first = word.chars().next().unwrap(); // split_whitespace never gives an empty word
        for upper in first.to_uppercase() {
            out.push(upper); // one character can have a longer upper-case form
        }
    }
    out
}

fn main() {
    let mut log = String::from("start");
    log.push_str(", step 1");
    log.push('!');
    let first = String::from("tic");
    let both = first + "-" + "tac";                  // `first` moved into `both`
    let menu = format!("{} | {} | {}", log, both, initials("élodie de la roche"));
    println!("{menu}");

    for word in ["cafe", "café", "naïve", "🦀rust", "日本"] {
        println!("{word:8} bytes={:2} chars={} first char={:?}", word.len(), word.chars().count(), word.chars().next().unwrap());
    }

    let city = "Montréal";
    println!("bytes of 'é': {:?}", "é".bytes().collect::<Vec<u8>>());
    println!("reversed: {}", city.chars().rev().collect::<String>());
    println!("upper: {}, contains \"réa\": {}, replaced: {}", city.to_uppercase(), city.contains("réa"), city.replace("é", "e"));
}