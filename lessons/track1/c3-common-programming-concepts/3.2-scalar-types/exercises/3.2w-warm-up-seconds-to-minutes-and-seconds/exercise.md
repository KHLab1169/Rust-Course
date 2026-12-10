# Warm-up: Seconds to minutes and seconds

Write min_sec(total) that splits a number of seconds into whole minutes and the seconds left over.

Specification:
- total is a u32.
- Return a String in the form "M min S s".

Examples:
- min_sec(61) returns "1 min 1 s"
- min_sec(125) returns "2 min 5 s"

Edge cases: min_sec(59) is "0 min 59 s"; min_sec(180) is "3 min 0 s".

## Hints

- Think of marbles: 61 marbles in bags of 60 fill 1 bag with 1 marble left. The bag count is total / 60.
- The leftover is total % 60: % gives what remains after the full bags are taken out.
- Put both into one string: format!("{minutes} min {seconds} s").

## Explanation

/ and % always come as a pair: / counts the full groups and % keeps what is left. Integer division throws the remainder away, which is exactly why you need % to get it back. The same two lines, with 3600 and then 60, split seconds into hours, minutes and seconds.
