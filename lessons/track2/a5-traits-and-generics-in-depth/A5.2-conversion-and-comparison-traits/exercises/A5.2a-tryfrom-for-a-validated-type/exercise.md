# TryFrom for a validated type

Implement TryFrom<u8> for a Weekday enum (1 = Monday ... 7 = Sunday) with a descriptive error, plus From<Weekday> for u8. Test round trips and an invalid value.

## Hints

- impl TryFrom<u8> for Weekday { type Error = String; fn try_from(n: u8) -> Result<Self, Self::Error> }
- Implementing TryFrom gives you u8::try_into() for free.
- For the reverse direction, cast the enum with as u8 after giving variants explicit values.

## Explanation

TryFrom is the standard way to say "this conversion can fail", and implementing it unlocks try_into everywhere. Never implement From for a conversion that can fail; From is a promise of success.

## Checklist

- Implement TryFrom<u8> for a Weekday enum (1 = Monday
- 7 = Sunday) with a descriptive error, plus From<Weekday> for u8
- Test round trips and an invalid value
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
