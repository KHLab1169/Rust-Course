# Count lines and words

Extend the first version to also print how many lines and words the file has, before printing the text.

## Hints

- contents.lines().count() counts lines.
- contents.split_whitespace().count() counts words.
- Print both with one println!.

## Explanation

lines() handles both \n and \r\n endings, so the count is right on Windows files too.

## Checklist

- Extend the first version to also print how many lines and words the file has, before printing the text
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
