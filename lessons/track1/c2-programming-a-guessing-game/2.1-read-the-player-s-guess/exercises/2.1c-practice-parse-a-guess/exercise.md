# Practice: Parse a guess

Write parse_guess(input) that turns a line typed by the player into a number, the way the guessing game does.

Specification:
- Ignore the spaces and the newline around the input.
- Return the number as a u32.
- If the line is not a number, stop the program with expect and the message "Please type a number!".

Examples:
- parse_guess("42\n") returns 42
- parse_guess("  7 ") returns 7
- parse_guess("abc") stops with "Please type a number!"

Edge cases: 0 is a number too, so parse_guess("0") returns 0.

## Hints

- input.trim() gives the text without the spaces and newline around it.
- parse() turns text into a number. The return type u32 tells it which kind of number to make.
- parse can fail, so it gives back a Result; .expect("Please type a number!") takes the number out, or stops the program with that message.

## Explanation

This is exactly the line from the guessing game: trim, then parse, then expect. Without trim, the newline that read_line keeps would make every guess fail to parse. Lesson 2.3 replaces expect with a match, so a bad line asks again instead of stopping.
