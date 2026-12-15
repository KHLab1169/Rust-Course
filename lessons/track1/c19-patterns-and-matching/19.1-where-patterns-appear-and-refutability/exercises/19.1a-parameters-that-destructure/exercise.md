# Parameters that destructure

Write distance with patterns in its parameters, and route_length, which adds up the distances between neighbouring points with a for loop.

Specification:
- fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 returns the straight-line distance between two points, using patterns in the parameters.
- fn route_length(points: &[(f64, f64)]) -> f64 returns the sum of the distances from each point to the next, in order.
- main prints the length of a route.

Examples:
- distance(&(0.0, 0.0), &(3.0, 4.0)) is 5.0, and the route [(0.0, 0.0), (3.0, 4.0), (6.0, 8.0)] has length 10.0.

Edge cases: a route with one point, or none, has length 0.0.

## Hints

- The pattern goes where the parameter name usually is.
- The formula is ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt().
- Loop with for w in points.windows(2) and add distance(&w[0], &w[1]).

## Explanation

windows(2) yields overlapping pairs of neighbours, perfect for routes and time series. The pattern in the parameter saves a line of let destructuring in the body.
