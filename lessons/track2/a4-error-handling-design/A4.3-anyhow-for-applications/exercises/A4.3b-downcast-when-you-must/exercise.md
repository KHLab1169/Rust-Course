# Downcast when you must

Write a function that can fail with either an io::Error or your own ValidationError, then use downcast_ref to give ValidationError a message of its own.

Use Box<dyn Error> here, where no crate is needed: it has the same downcast_ref. Then, in your own project, return an anyhow::Error instead and call downcast_ref on it in main.

Specification:
- struct ValidationError(String), which displays as "invalid: " and its text, is written for you.
- fn check(name: &str) -> Result<(), Box<dyn Error>> returns a ValidationError with the text "name is empty" when name is empty. Otherwise it asks std::fs::metadata about the file called name, and passes an io::Error on.
- fn describe(err: &(dyn Error + 'static)) -> String returns "user mistake: " and the error for a ValidationError, and "system problem: " and the error for any other.

Examples:
- The error from check("") is described as "user mistake: invalid: name is empty".

Edge cases: go by the type of the error, not by its text. Another kind of error whose message happens to start with "invalid" is a system problem.

## Hints

- return Err(ValidationError(...).into()); turns your error into the boxed one.
- match err.downcast_ref::<ValidationError>() gives Some for your own error and None for any other.
- In your project, anyhow::Error has downcast_ref too, so only the types change.

## Explanation

Downcasting recovers the concrete type when an application genuinely needs to react differently. If you find yourself downcasting often, a typed error enum is probably the better design.

## Checklist

- In your project, the function returns an anyhow::Error, from either an io::Error or your own ValidationError
- An io::Error gets the ordinary message, and a ValidationError gets the special one
- In main, use downcast_ref to print a special message for ValidationError only
- cargo build shows no warnings
- cargo clippy has nothing to report
