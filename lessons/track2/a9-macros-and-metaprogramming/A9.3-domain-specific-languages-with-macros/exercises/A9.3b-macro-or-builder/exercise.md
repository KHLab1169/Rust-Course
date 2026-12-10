# Macro or builder

For each case decide whether you would write a macro, a builder API or a plain function, and give a one-sentence reason: (1) defining 40 similar error variants with messages, (2) configuring an HTTP client with optional settings, (3) a test table with 30 input/output pairs, (4) formatting a log line.

## Hints

- Macros shine when you need to generate items (types, functions, impls).
- Builders shine for optional configuration that IDEs can autocomplete.
- Prefer the simplest tool that removes the repetition.

## Explanation

Macros are powerful but cost readability, compile errors and tooling support. Use them to generate items or remove heavy repetition, and reach for functions and builders first otherwise.

## Checklist

- For each case decide whether you would write a macro, a builder API or a plain function, and give a one-sentence reason: (1) defining 40 similar error variants with messages, (2) configuring an HTTP client with optional settings, (3) a test table with 30 input/output pairs, (4) formatting a log line
- You could explain each point out loud to someone else
