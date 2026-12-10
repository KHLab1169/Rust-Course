# Recap: Error handling

## Summary

- panic! is for unrecoverable states and bugs; it unwinds by default and prints where it happened.
- Result<T, E> is Ok(T) or Err(E); match on it, or use unwrap_or, map and friends.
- The ? operator propagates errors early and converts them with From; it needs a function returning Result.
- main can return Result<(), Box<dyn Error>> so ? works there too.
- Encode rules in types with private fields and checked constructors, so the rest of the code can trust the values.

## Functions

| Call | What it does |
| --- | --- |
| panic!("msg") | Stop with a message. |
| assert!(cond, "msg") | Panic when a condition is false. |
| result? | Return the error early or take the Ok value. |
| r.unwrap() / r.expect("why") | Take the value or panic. |
| r.unwrap_or(default) | Take the value or a fallback. |
| Box<dyn Error> | Any error type, handy for main and scripts. |
| e.kind() == io::ErrorKind::NotFound | Check which I/O error happened. |

## Next

Chapter 10 covers generics, traits and lifetimes, the tools that let you write code once for many types.
