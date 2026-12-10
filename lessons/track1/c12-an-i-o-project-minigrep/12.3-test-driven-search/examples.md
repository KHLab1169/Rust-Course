# Examples for 12.3

## Worked example: search, test first

The returned slices point into contents, not query, so contents and the result share 'a. The backslash after the opening quote stops the string from starting with a newline.

## Example 1: search, written test first

The tests fixed the behaviour before the loop existed: "duct" matches inside "productive" but not "Duct" (search is case-sensitive), and a missing word gives an empty vector. The backslash after the opening quote keeps the text from starting with a newline. All four pass.

## Example 2: Without the lifetime the compiler cannot tell what the result borrows

With two reference parameters, the elision rules cannot decide whether the returned slices borrow from `query` or from `contents`, so the compiler asks for a lifetime parameter and suggests one. Adding `<'a>` on `contents` and the return type states the truth: results come from the contents.
