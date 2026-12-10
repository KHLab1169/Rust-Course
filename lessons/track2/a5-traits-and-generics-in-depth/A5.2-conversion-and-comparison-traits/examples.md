# Examples for A5.2

## Worked example: A Version type that plays well with std

Implementing FromStr makes .parse() work, From gives you .into() for free, and Ord makes sort, max and BTreeMap keys work. Comparing tuples gives correct numeric ordering (1.10 after 1.2), which string comparison would get wrong. Ord, PartialOrd, Eq and Hash must all agree.

## Example 1: A Version type that plays well with std

Deriving the comparison traits with fields ordered major, minor, patch sorted versions numerically (1.2.3 < 1.2.10 < 1.10.0, unlike string sorting). `FromStr` enabled `.parse()`, `From` a tuple conversion that also made `.into()` work, `TryFrom` a checked conversion from a slice, and `AsRef`/`Into` let `describe` accept several argument types.

## Example 2: AsRef and Borrow in std's own APIs

`impl AsRef<Path>` let one function accept a literal, a String, a PathBuf and a Path, the same technique `std::fs` uses. The map's keys are `String`, yet `get("tea")` works because String implements `Borrow<str>`. NaN not equalling itself is exactly why floats implement only `PartialEq` and `PartialOrd`.
