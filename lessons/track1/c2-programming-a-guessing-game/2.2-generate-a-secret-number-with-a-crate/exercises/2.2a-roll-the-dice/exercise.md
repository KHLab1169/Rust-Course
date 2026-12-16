# Roll the dice

Create a project, add rand, and print the results of rolling two six-sided dice and their total.

## Hints

- cargo add rand@0.9 adds the dependency. Plain cargo add rand installs a newer version, where this code needs changes.
- let mut rng = rand::rng(); then rng.random_range(1..=6) gives a number from 1 to 6.
- Store each roll in its own variable and add them up.

## Explanation

Keeping one rng in a variable is tidier than calling rand::rng() twice. The range 1..=6 includes both ends; 1..6 would never roll a six, a classic off-by-one bug.

## Checklist

- Create a project, add rand, and print the results of rolling two six-sided dice and their total
- Each die can show 1 and 6: the range is 1..=6
- The total matches the two rolls printed
- cargo build shows no warnings
- cargo clippy has nothing to report
