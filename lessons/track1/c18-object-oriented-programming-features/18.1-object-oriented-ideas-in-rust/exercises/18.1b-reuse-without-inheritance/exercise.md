# Reuse without inheritance

Give three types (Circle, Square, Hexagon) a shared describe method through a Shape trait with required name and area methods and a default describe that uses them.

## Hints

- trait Shape { fn name(&self) -> String; fn area(&self) -> f64; fn describe(&self) -> String { ... } }
- Each type implements only name and area.
- A regular hexagon with side s has area 3 * sqrt(3) / 2 * s squared.

## Explanation

The default method plays the role an inherited method would in other languages, but there is no hidden parent state, so each type stays simple and the shared behaviour is spelled out in the trait.

## Checklist

- Give three types (Circle, Square, Hexagon) a shared describe method through a Shape trait with required name and area methods and a default describe that uses them
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
