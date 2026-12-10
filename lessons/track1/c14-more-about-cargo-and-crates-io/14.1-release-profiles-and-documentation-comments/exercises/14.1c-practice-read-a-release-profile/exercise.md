# Practice: Read a release profile

Write release_settings(cargo_toml) that reads the [profile.release] section of a Cargo.toml.

Specification:
- Return a HashMap<String, String> of the key = value lines in that section only, with spaces and surrounding double quotes removed from values.
- The section ends at the next line that starts with [.
- Ignore blank lines and lines starting with #.

Examples:
- for a file with [profile.release] then opt-level = 3 and lto = "fat", the map has opt-level "3" and lto "fat"

Edge cases: no release section gives an empty map; keys in [profile.dev] are not included.

## Hints

- Remember which section you're in with a bool that changes at every [header] line.
- split_once('=') splits a line into key and value.
- trim() then trim_matches('"') cleans up the value.

## Explanation

Release profiles are how you trade compile time for speed (opt-level, lto, codegen-units). Reading the section with a small state flag is a pattern that works for any INI-style file; for real TOML, the toml crate does it properly.
