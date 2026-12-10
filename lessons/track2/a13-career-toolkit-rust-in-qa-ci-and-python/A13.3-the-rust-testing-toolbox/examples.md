# Examples for A13.3

## Worked example: A property test by hand, with a seeded generator

A property says something about every input: decoding an encoding gives the original back, and two neighbouring runs never have the same character. proptest does this properly: it generates smarter inputs, shrinks a failure to the smallest case and saves it in proptest-regressions/ so it's tried again on every run. The seed here makes failures reproducible, which matters just as much.

## Example 1: Compare a fast function with a simple oracle

The oracle pattern is the easiest property to write when you're optimising: keep the slow version as the specification and check the fast one against it. Edge cases (0, all ones, the top bit) are listed explicitly, because random inputs rarely hit them.

## Example 2: What a surviving mutant looks like

Both suites cover every line of `discount`, so coverage can't tell them apart. Only the strong suite tests the boundary value 5000, which is where `>=` and `>` disagree. That's the case mutation testing pushes you to add.
