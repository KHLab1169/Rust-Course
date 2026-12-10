# Two answers

Ask for a first name and then a last name, read each into its own String, and print the full name on one line.

## Hints

- You need two separate mutable Strings.
- Call read_line once for each.
- Use two {} placeholders in one println!.

## Explanation

read_line appends to the string you give it, which is why each answer needs its own empty String. Reusing one String without clearing it would join both answers together.

## Checklist

- Ask for a first name and
- A last name, read each into its own String, and print the full name on one line
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
