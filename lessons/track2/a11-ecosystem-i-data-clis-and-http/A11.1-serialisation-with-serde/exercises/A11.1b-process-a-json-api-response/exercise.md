# Process a JSON API response

Parse a JSON array of issues (id, title, labels, an optional assignee) from a string, ignoring unknown fields, then print the titles of unassigned issues labelled "bug".

Write the part that chooses the issues here first. Then, in your own project, let serde and serde_json fill the structs from JSON.

Specification:
- struct Issue is written for you.
- fn unassigned_bugs(issues: &[Issue]) -> Vec<String> returns "#" and the id, a space and the title, such as "#1 Crash on login", for every issue that has the label bug and no assignee, in their order.

Examples:
- An issue labelled bug and docs, without an assignee, is included. The same issue assigned to noor is not.

Edge cases: an issue without labels is never included. The label has to be exactly bug, so debug doesn't count.

## Hints

- Fields not listed in the struct are ignored by default.
- Use Option<String> for assignee.
- Filter with issue.assignee.is_none() && issue.labels.iter().any(|l| l == "bug").

## Explanation

Ignoring unknown fields means your code keeps working when the API adds new ones. Add #[serde(deny_unknown_fields)] instead when you want strictness, for example for configuration files.

## Checklist

- In your project, parse a JSON array of issues (id, title, labels, an optional assignee) from a string, ignoring unknown fields
- An issue with an unknown field and no assignee still parses
- Print the titles of unassigned issues labelled "bug"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
