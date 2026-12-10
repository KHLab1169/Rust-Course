# A plugin pipeline

Define trait Step { fn name(&self) -> &str; fn apply(&self, input: String) -> String; } and build a Vec<Box<dyn Step>> pipeline with Trim, Upper and Replace { from, to } steps. Run text through every step and log each step's name.

## Hints

- Each step is its own struct implementing Step.
- Fold the text through the steps with steps.iter().fold(text, |acc, s| s.apply(acc)).
- Replace holds the two strings as fields.

## Explanation

Users can add their own Step types without changing run, which is the open-closed principle in practice. This shape appears in middleware stacks, log processors and test harnesses.

## Checklist

- Define trait Step { fn name(&self) -> &str; fn apply(&self, input: String) -> String; } and build a Vec<Box<dyn Step>> pipeline with Trim, Upper and Replace { from, to } steps
- Run text through every step and log each step's name
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
