trait Step {
    fn name(&self) -> &str;
    fn apply(&self, input: String) -> String;
}

struct Trim;
struct Upper;
struct Replace { from: String, to: String }

impl Step for Trim {
    fn name(&self) -> &str { "trim" }
    fn apply(&self, s: String) -> String { s.trim().to_string() }
}
impl Step for Upper {
    fn name(&self) -> &str { "upper" }
    fn apply(&self, s: String) -> String { s.to_uppercase() }
}
impl Step for Replace {
    fn name(&self) -> &str { "replace" }
    fn apply(&self, s: String) -> String { s.replace(&self.from, &self.to) }
}

fn run(steps: &[Box<dyn Step>], text: &str) -> String {
    steps.iter().rev().fold(text.to_string(), |acc, s| {
        println!("applying {}", s.name());
        s.apply(acc)
    })
}

fn main() {
    let steps: Vec<Box<dyn Step>> = vec![
        Box::new(Trim),
        Box::new(Replace { from: "rust".into(), to: "Rust".into() }),
        Box::new(Upper),
    ];
    println!("{}", run(&steps, "  i like rust  "));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_matters() {
        let s: Vec<Box<dyn Step>> = vec![Box::new(Upper), Box::new(Replace { from: "A".into(), to: "4".into() })];
        assert_eq!(run(&s, "banana"), "B4N4N4");
    }
}
