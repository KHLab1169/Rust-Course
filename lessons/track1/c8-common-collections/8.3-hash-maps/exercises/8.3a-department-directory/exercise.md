# Department directory

Build the book's exercise: read commands like "Add Sally to Engineering" from an array, store people per department in a HashMap<String, Vec<String>>, then print each department with its people sorted alphabetically.

## Hints

- Split each command into words and match on ["Add", name, "to", dept].
- map.entry(dept.to_string()).or_default().push(name.to_string());
- Collect the keys, sort them, then sort each Vec before printing.

## Explanation

Matching on a slice pattern ["Add", name, "to", dept] checks the shape and pulls out the parts in one step, and anything else is ignored. or_default creates an empty Vec the first time a department appears.

## Checklist

- Build the book's exercise: read commands like "Add Sally to Engineering" from an array, store people per department in a HashMap<String, Vec<String>>
- Print each department with its people sorted alphabetically
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
