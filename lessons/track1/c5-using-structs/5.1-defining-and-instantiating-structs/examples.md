# Examples for 5.1

## Worked example: Structs in every shape

..u1 copies the remaining fields from u1. Because username is a String, it moves into u2, so u1 can no longer be used as a whole. Fields hold owned types like String, so the struct owns its data; holding references needs lifetimes, covered in Chapter 10.

## Example 1: Structs in every shape

`new_user` used field init shorthand. Ben's instance took `active` and `logins` from Ada through update syntax; those are Copy, so Ada keeps them, and her name and email were not used by the update, so they stay hers too. Tuple structs give names to tuples, and `#[derive(Debug)]` makes every shape printable with `{:?}`.

## Example 2: Update syntax moves Strings

`..base` moved `host`, a String, out of `base`, so `base` can no longer be used as a whole. The compiler explains that a partial move occurred. Cloning the field (`host: base.host.clone()`) or using `..base.clone()` keeps `base` intact.
