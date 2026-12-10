# Practice: Bump a version number

Write bump(version, part) that increases a semantic version number before you publish a crate.

Specification:
- version is "MAJOR.MINOR.PATCH" with three whole numbers.
- part is "major", "minor" or "patch".
- A major bump resets minor and patch to 0; a minor bump resets patch to 0.
- Return Err("invalid version: TEXT") for a badly formed version and Err("unknown part: TEXT") for any other part.

Examples:
- bump("1.4.2", "minor") returns Ok("1.5.0")
- bump("1.4.2", "major") returns Ok("2.0.0")

Edge cases: "1.4", "1.4.2.0" and "1.x.2" are invalid; "0.9.9" with "patch" gives "0.9.10".

## Hints

- Split on '.', parse each part, and collect into Result<Vec<u64>, _> to stop at the first bad part.
- A slice pattern let [major, minor, patch] = nums[..] else { ... } checks there are exactly three.
- match on part returns the new triple.

## Explanation

Collecting into a Result and the slice pattern together reject every malformed version with very little code. Under semver, a minor bump promises compatibility, which is why patch resets to 0; cargo publish refuses a version that's already on crates.io.
