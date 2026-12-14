# Traffic light

Write two methods for a traffic Light enum: next(&self), the light that comes after this one, and seconds(&self), how long it stays on. main prints a full cycle starting from Red.

Specification:
- Light is defined for you, with Red, Yellow and Green.
- The cycle is Red, then Green, then Yellow, then Red again.
- Red stays on for 30 seconds, Green for 25 and Yellow for 4.

Examples:
- Light::Red.next() returns Light::Green
- Light::Yellow.seconds() returns 4

Edge cases: three calls of next from any light bring you back to the same light.

## Hints

- Both methods are a match self with one arm per colour.
- next returns a new Light: Light::Red => Light::Green, and so on.
- The enum derives Copy, so main can keep calling methods on light and replace it with light = light.next().

## Explanation

Putting the order in one match means the cycle is written once, and the compiler checks every colour has a next one. The enum derives PartialEq so lights can be compared with ==, which the tests use.
