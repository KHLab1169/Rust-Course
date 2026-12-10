# Practice: Does it fit?

Define a Rect struct and two functions that work with it.

Specification:
- Rect has public fields width: u32 and height: u32 and derives Debug.
- area(r: &Rect) returns width times height.
- fits_inside(inner: &Rect, outer: &Rect) returns true if inner fits inside outer, either as it is or turned 90 degrees. Touching the edges counts as fitting.

Examples:
- fits_inside(&Rect { width: 2, height: 5 }, &Rect { width: 6, height: 3 }) is true (turned)

Edge cases: equal rectangles fit; a rectangle with a larger area never fits.

## Hints

- Borrow the rectangles (&Rect): the functions only read them.
- Check two layouts: as it is, and with width and height swapped.
- Use <= so touching the edges counts.

## Explanation

Passing &Rect keeps ownership with the caller. Writing each layout as a named boolean makes the rule readable and easy to test one condition at a time.
