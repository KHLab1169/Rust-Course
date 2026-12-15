# TryFrom for a validated type

Implement TryFrom<u8> for a Weekday enum (1 = Monday ... 7 = Sunday) with a descriptive error, plus From<Weekday> for u8. Test round trips and an invalid value.

Specification:
- #[repr(u8)] enum Weekday { Mon = 1, Tue, Wed, Thu, Fri, Sat, Sun } is written for you.
- impl TryFrom<u8> for Weekday with type Error = String: 1 to 7 give Mon to Sun, and any other n gives Err("n is not a weekday number (1-7)").
- impl From<Weekday> for u8 gives the day's number back.
- Write your own round-trip test: it isn't graded.

Examples:
- Weekday::try_from(5) is Ok(Weekday::Fri), and u8::from(Weekday::Fri) is 5.
- Weekday::try_from(9) is Err("9 is not a weekday number (1-7)").

Edge cases: 0 is not a weekday. Because TryFrom is implemented, 5u8.try_into() works too.

## Hints

- impl TryFrom<u8> for Weekday { type Error = String; fn try_from(n: u8) -> Result<Self, Self::Error> { ... } }
- Implementing TryFrom gives you u8::try_into() for free.
- For the reverse direction, cast the enum with as u8: the variants already have explicit values.

## Explanation

TryFrom is the standard way to say "this conversion can fail", and implementing it unlocks try_into everywhere. Never implement From for a conversion that can fail; From is a promise of success.
