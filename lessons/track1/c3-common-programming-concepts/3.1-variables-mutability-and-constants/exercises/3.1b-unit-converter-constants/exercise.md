# Unit converter constants

Define constants for centimetres per inch and metres per mile, and use them in inches_to_cm(inches) and miles_to_metres(miles).

Specification:
- CM_PER_INCH is an f64 constant with the value 2.54, and METRES_PER_MILE is an f64 constant with the value 1609.344.
- inches_to_cm(inches) and miles_to_metres(miles) take an f64 and return an f64, using the constants.
- main is written for you: it prints how many centimetres are in 12 inches and how many metres are in 26.2 miles.

Examples:
- inches_to_cm(12.0) returns 30.48
- miles_to_metres(26.2) returns about 42164.8

Edge cases: inches_to_cm(0.0) is 0.0; miles_to_metres(1.0) is exactly METRES_PER_MILE.

## Hints

- Constants need a type: const CM_PER_INCH: f64 = 2.54;
- Constant names are written in SCREAMING_SNAKE_CASE.
- Each function is one multiplication: inches * CM_PER_INCH.

## Explanation

A constant names a number once, so a typo can't creep into one of several copies, and the name says what the number means. {:.1} in main formats a float with one decimal place. Writing 12 instead of 12.0 would make inches an integer, and Rust will not multiply an integer by an f64 without an explicit conversion.
