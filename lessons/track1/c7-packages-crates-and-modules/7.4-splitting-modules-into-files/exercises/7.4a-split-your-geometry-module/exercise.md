# Split your geometry module

Take the geometry module from lesson 7.2 and move it into src/geometry.rs in a Cargo project, keeping main.rs to a mod line and main.

## Hints

- main.rs keeps only mod geometry; and fn main.
- The body of the old mod geometry { ... } block goes into geometry.rs without the mod line or braces.
- Run cargo run to confirm nothing changed.

## Explanation

The contents of geometry.rs are exactly what used to sit inside the braces. A common mistake is writing mod geometry; again inside geometry.rs, which tells the compiler to look for a nested module.

## Checklist

- Take the geometry module from lesson 7.2 and move it into src/geometry.rs in a Cargo project, keeping main.rs to a mod line and main
- You could explain each point out loud to someone else
