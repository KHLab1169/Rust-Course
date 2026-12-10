# Predict, then compile

Write down whether each line compiles before you try it: (1) let a = String::from("x"); let b = a; println!("{a}"); (2) the same with let b = a.clone(); (3) let n = 3; let m = n; println!("{n}");. Then fix any that fail.

## Hints

- A String moves when assigned; an integer is copied.
- Case 1 fails with borrow of moved value.
- Clone or print b instead of a to fix case 1.

## Explanation

Predicting before compiling is the fastest way to build a mental model of ownership. Reach for clone when you truly need two independent values, but not just to silence the compiler; often a reference (next lesson) is the better fix.

## Checklist

- Write down whether each line compiles before you try it: (1) let a = String::from("x"); let b = a; println!("{a}"); (2) the same with let b = a.clone(); (3) let n = 3; let m = n; println!("{n}");
- Then fix any that fail
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
