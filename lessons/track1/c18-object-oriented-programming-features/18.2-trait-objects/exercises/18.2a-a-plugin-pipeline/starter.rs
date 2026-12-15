trait Step {
    fn name(&self) -> &str;
    fn apply(&self, input: String) -> String;
}

struct Trim;
struct Upper;
struct Replace { from: String, to: String }

impl Step for Trim {
    fn name(&self) -> &str { "trim" }
    fn apply(&self, s: String) -> String { todo!() }
}
impl Step for Upper {
    fn name(&self) -> &str { "upper" }
    fn apply(&self, s: String) -> String { todo!() }
}
impl Step for Replace {
    fn name(&self) -> &str { "replace" }
    fn apply(&self, s: String) -> String { todo!() }
}

fn run(steps: &[Box<dyn Step>], text: &str) -> String {
    todo!()
}

fn main() {
    let steps: Vec<Box<dyn Step>> = vec![
        Box::new(Trim),
        Box::new(Replace { from: "rust".into(), to: "Rust".into() }),
        Box::new(Upper),
    ];
    println!("{}", run(&steps, "  i like rust  "));
}
