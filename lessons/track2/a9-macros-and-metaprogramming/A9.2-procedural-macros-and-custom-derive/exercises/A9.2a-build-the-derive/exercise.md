# Build the derive

Create a workspace with describe_derive (proc-macro) and app crates, implement the Describe derive from the example, and add a test in app that checks the output for a struct with three fields. Then try it on an enum and read the error.

## Hints

- The workspace Cargo.toml lists both members; app depends on describe_derive by path.
- cargo expand (cargo install cargo-expand) shows the generated code.
- The enum case should show your "Describe only supports structs" message underlined at the enum's name.

## Explanation

cargo expand is the essential debugging tool for macros, because it shows exactly what your macro produced. Good error spans are the difference between a pleasant macro and a frustrating one.

## Checklist

- Create a workspace with describe_derive (proc-macro) and app crates, implement the Describe derive from the example, and add a test in app that checks the output for a struct with three fields
- Then try it on an enum and read the error
- You could explain each point out loud to someone else
