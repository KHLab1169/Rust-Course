# Practice: Where Cargo puts your program

Write binary_path(name, profile) that returns the path where cargo build puts a program, using forward slashes.

Specification:
- cargo build puts a program in target/debug/NAME; cargo build --release puts it in target/release/NAME.
- profile is the folder name, "debug" or "release".

Examples:
- binary_path("hello", "debug") returns "target/debug/hello"
- binary_path("hello", "release") returns "target/release/hello"

## Hints

- The path always starts with target/.
- Then comes the profile folder, then the program's name: target/PROFILE/NAME.
- Build it with format!("target/{profile}/{name}").

## Explanation

The debug and release folders sit side by side under target/, which is why a release build doesn't replace the program you were debugging.
