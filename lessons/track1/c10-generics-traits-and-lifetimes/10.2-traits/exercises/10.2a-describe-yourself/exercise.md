# Describe yourself

Implement a Describe trait for a Dog, a Car and i32, and write describe_twice(x), which works for anything that implements it.

Specification:
- trait Describe { fn describe(&self) -> String; }, Dog { name } and Car { model, year } are given.
- A Dog describes itself as "a dog called NAME", a Car as "a YEAR MODEL", and an i32 as "the number N".
- describe_twice(x: &impl Describe) -> String returns the description twice, separated by "; ".
- print_description(item: &impl Describe) prints one description; main calls it for each.

Examples:
- Dog { name: String::from("Rex") }.describe() returns "a dog called Rex"
- Car { model: String::from("Civic"), year: 2019 }.describe() returns "a 2019 Civic"
- describe_twice(&7) returns "the number 7; the number 7"

Edge cases: negative numbers describe themselves too: "the number -3".

## Hints

- Each impl Describe for TYPE { fn describe(&self) -> String { ... } } is one format!.
- Inside impl Describe for i32, self is a &i32, so format!("the number {self}") works.
- format!("{0}; {0}", text) repeats one value: {0} is the first argument.

## Explanation

&impl Describe accepts any type that implements the trait, so describe_twice and print_description work for dogs, cars and numbers alike. Implementing your own trait for a standard type like i32 is allowed because the trait is yours.
