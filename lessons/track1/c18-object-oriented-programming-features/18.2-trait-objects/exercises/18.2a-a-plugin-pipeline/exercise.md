# A plugin pipeline

Build a pipeline of Box<dyn Step> values with Trim, Upper and Replace steps, and write run, which passes text through every step in order and logs each step's name.

Specification:
- trait Step { fn name(&self) -> &str; fn apply(&self, input: String) -> String; } is written for you.
- Trim removes whitespace from both ends; Upper turns the text into capitals; Replace { from: String, to: String } replaces every from with to. Their names are "trim", "upper" and "replace".
- fn run(steps: &[Box<dyn Step>], text: &str) -> String applies the steps in order, printing "applying <name>" before each, and returns the result.

Examples:
- With the steps Trim, Replace { from: "rust", to: "Rust" } and Upper, run(&steps, "  i like rust  ") returns "I LIKE RUST".

Edge cases: the order matters: Upper then Replace { from: "A", to: "4" } turns "banana" into "B4N4N4". With no steps, run returns the text unchanged.

## Hints

- Each step is its own struct implementing Step.
- Fold the text through the steps: steps.iter().fold(text.to_string(), |acc, s| s.apply(acc)).
- Replace's apply is s.replace(&self.from, &self.to).

## Explanation

Users can add their own Step types without changing run, which is the open-closed principle in practice. This shape appears in middleware stacks, log processors and test harnesses.
