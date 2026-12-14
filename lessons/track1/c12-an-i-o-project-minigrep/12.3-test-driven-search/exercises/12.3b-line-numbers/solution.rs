pub fn search_numbered<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let mut results = Vec::new();
    for (i, line) in contents.lines().enumerate() {
        if line.contains(query) {
            results.push((i + 1, line));
        }
    }
    results
}

fn main() {
    let text = "one\ntwo\nthree two";
    for (n, line) in search_numbered("two", text) {
        println!("{n} {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_from_one() {
        let text = "one\ntwo\nthree two";
        assert_eq!(search_numbered("two", text), vec![(2, "two"), (3, "three two")]);
    }
}