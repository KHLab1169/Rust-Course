# Practice: Workspace members

Write workspace_members(cargo_toml) that lists the members of a Cargo workspace.

Specification:
- Find the members = [...] entry in the [workspace] section; the list may span several lines.
- Return the member paths without quotes, in order, as Vec<String>.
- Return an empty Vec if there is no [workspace] section or no members entry.

Examples:
- "[workspace]\nmembers = [\"adder\", \"add_one\"]" gives ["adder", "add_one"]

Edge cases: a list split over lines with a trailing comma works; members in a [package] section don't count.

## Hints

- Find "[workspace]" and cut the text there; the section ends at the next line starting with [.
- Find the [ and ] after members, and split what's between on commas.
- A trailing comma gives an empty last piece: filter it out.

## Explanation

A workspace shares one Cargo.lock and target folder between crates, so they build once and agree on dependency versions. This exercise is string slicing with find and ranges; for real tools, cargo metadata gives the same information as JSON.
