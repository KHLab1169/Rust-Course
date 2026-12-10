# Walk the error chain

Write fn report(e: &dyn std::error::Error) -> String that prints an error and every source below it, one per line with "caused by", and use it on the ConfigError from the example.

## Hints

- Start with e.to_string(), then loop with let mut cur = e.source();
- while let Some(s) = cur { ...; cur = s.source(); }
- Join the lines with newlines.

## Explanation

Printing the whole chain gives users and logs both the high-level story and the root cause. anyhow does exactly this with {:#} or {:?}, which the next lessons use.

## Checklist

- Write fn report(e: &dyn std::error::Error) -> String that prints an error and every source below it, one per line with "caused by", and use it on the ConfigError from the example
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
