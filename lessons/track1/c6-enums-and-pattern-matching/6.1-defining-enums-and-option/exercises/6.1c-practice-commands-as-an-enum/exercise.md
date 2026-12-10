# Practice: Commands as an enum

Define an enum Command and a function describe(command) that turns one into text.

Specification:
- Command has four variants: Quit, Move { x: i32, y: i32 }, Say(String) and Color(u8, u8, u8).
- describe returns:
- "quit" for Quit
- "move to (x, y)" for Move, such as "move to (3, -1)"
- "say: TEXT" for Say
- "color #RRGGBB" for Color, as two upper-case hex digits each, such as "color #FF8000"

Examples:
- describe(&Command::Say("hi".into())) returns "say: hi"

Edge cases: describe(&Command::Color(0, 0, 0)) returns "color #000000".

## Hints

- match on the enum and give one arm per variant.
- Fields are bound by name in Move { x, y } and by position in Color(r, g, b).
- {r:02X} prints a number as two upper-case hex digits with a leading zero.

## Explanation

Enums with data let each variant carry exactly what it needs, and match makes you handle every variant: add a fifth one and this function stops compiling until you handle it. The 02 in the format spec is what keeps 0 as 00.
