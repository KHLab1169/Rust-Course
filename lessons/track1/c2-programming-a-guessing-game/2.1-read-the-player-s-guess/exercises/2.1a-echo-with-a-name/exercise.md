# Echo with a name

Ask for the player's name, read it with read_line, and print "Welcome, NAME!" without the trailing newline.

## Hints

- Start with use std::io; at the top of the file.
- Create the String with String::new() and pass &mut name to read_line.
- Call .trim() on the name when you print it.

## Explanation

Without trim, the newline from Enter is printed too, so the ! ends up on the next line. Passing &mut name lets read_line change your string without taking ownership of it, an idea Chapter 4 explains fully.

## Checklist

- Ask for the player's name, read it with read_line, and print "Welcome, NAME!" without the trailing newline
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
