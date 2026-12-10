# Practice: A CSV line parser, tested from the outside

Write parse_csv_line(line) that splits one line of comma-separated values, handling quoted fields.

Specification:
- Fields are separated by commas.
- A field in double quotes may contain commas; the quotes are removed.
- Inside quotes, two double quotes ("") stand for one " character.
- Return Vec<String>.

Examples:
- parse_csv_line("a,b,c") returns ["a", "b", "c"]
- parse_csv_line("tea,\"1,50\",jam") returns ["tea", "1,50", "jam"]
- parse_csv_line("\"say \"\"hi\"\"\"") returns ["say \"hi\""]

Edge cases: "" returns [""]; "a," returns ["a", ""].

## Hints

- Walk through the characters, remembering whether you are inside quotes.
- peekable() lets you look at the next character to spot "".
- std::mem::take(&mut field) hands over the finished field and leaves an empty String.

## Explanation

A tiny state machine (inside quotes or not) handles every case, and each test pins down one rule. In a Cargo project these tests could live in tests/csv.rs as integration tests, since they only use the public function.
