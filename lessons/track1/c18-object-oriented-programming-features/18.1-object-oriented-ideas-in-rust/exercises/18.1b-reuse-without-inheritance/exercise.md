# Reuse without inheritance

Give Circle, Square and Hexagon a shared describe method through a Shape trait: name and area are required, and describe is a default method that uses them.

Specification:
- trait Shape has the required methods fn name(&self) -> String and fn area(&self) -> f64, and a default method fn describe(&self) -> String that returns "<name> with area <area>", with the area to 2 decimal places.
- struct Circle(f64) holds a radius, Square(f64) a side and Hexagon(f64) the side of a regular hexagon. Their names are "circle", "square" and "hexagon".
- Each type implements only name and area.

Examples:
- Circle(1.0).describe() is "circle with area 3.14", Square(2.0).describe() is "square with area 4.00", and Hexagon(1.0).describe() is "hexagon with area 2.60".

Edge cases: any other type that implements name and area gets describe for free.

## Hints

- describe's default body is format!("{} with area {:.2}", self.name(), self.area()).
- A circle's area is std::f64::consts::PI * r * r.
- A regular hexagon with side s has area 3 * sqrt(3) / 2 * s squared: 3.0 * 3f64.sqrt() / 2.0 * s * s.

## Explanation

The default method plays the role an inherited method would in other languages, but there is no hidden parent state, so each type stays simple and the shared behaviour is spelled out in the trait.
