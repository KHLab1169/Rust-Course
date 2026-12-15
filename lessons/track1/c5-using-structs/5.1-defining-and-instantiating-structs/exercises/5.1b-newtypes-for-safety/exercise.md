# Newtypes for safety

Create tuple structs Meters(f64) and Feet(f64), and a function to_feet(m: Meters) -> Feet. Show that passing a Feet where Meters is expected does not compile.

## Hints

- struct Meters(f64); and struct Feet(f64);
- Read the inner number with m.0.
- One metre is about 3.28084 feet.

## Explanation

Both types hold an f64, but the compiler treats them as different, so you cannot mix units by accident. This newtype pattern costs nothing at run time and comes back in Chapter 20.

## Checklist

- Create tuple structs Meters(f64) and Feet(f64), and a function to_feet(m: Meters) -> Feet
- Meters(1.0) converts to about 3.28 feet
- The line that doesn't compile is commented out, with the error noted beside it
- Show that passing a Feet where Meters is expected does not compile
- cargo clippy has nothing to report
