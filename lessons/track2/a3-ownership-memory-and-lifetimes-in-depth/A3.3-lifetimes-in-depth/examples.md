# Examples for A3.3

## Worked example: Two lifetimes and a 'static bound

T: 'static does not mean the value lives forever; it means the type holds no references that could expire, so owned types like String and Vec qualify. Naming the lifetime 'src on the return type, instead of letting elision tie it to &mut self, is what lets tokens outlive the parser.

## Example 1: Two lifetimes and a 'static bound

Because the tokens are tied to `'src` only, `first_tokens` could return them after its local separator list and tokenizer were dropped; with a single lifetime for both borrows, this would not compile. `keep_forever` accepted an owned String and Vec as `'static`, since they contain no borrowed data, and a string literal, which is a `&'static str`.

## Example 2: A borrowed value is not 'static

`&str` borrowed from a local String is not `'static`: the thread could outlive `name`. The compiler explains that `name` does not live long enough for the `'static` requirement. Passing the String itself (`keep_forever(name)`) satisfies the bound, because an owned String contains no short-lived references.
