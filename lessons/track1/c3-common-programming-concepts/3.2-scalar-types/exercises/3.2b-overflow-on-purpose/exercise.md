# Overflow on purpose

In main, add the u8 values 200 and 100 with saturating_add and with wrapping_add, and print both results. Then add 200 and 50 with saturating_add and print that too.

## Hints

- Give both numbers the type u8: let a: u8 = 200;
- a.saturating_add(b) stops at the largest u8, 255.
- a.wrapping_add(b) starts again from 0 after 255, so 300 becomes 44.

## Explanation

A plain a + b would panic in a debug build, because 300 doesn't fit in a u8. Naming the behaviour you want turns overflow into a decision instead of a crash. checked_add, which reports overflow as a missing value, comes back in chapter 6 with Option.

## Checklist

- In main, add 200u8 and 100u8 with saturating_add and with wrapping_add and print both results
- Add 200 and 50 with saturating_add and print it
- Explain why the two methods give 255 and 44
- cargo build shows no warnings
- You could explain each point out loud to someone else
