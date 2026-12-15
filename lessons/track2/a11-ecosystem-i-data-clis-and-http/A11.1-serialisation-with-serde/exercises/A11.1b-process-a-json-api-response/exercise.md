# Process a JSON API response

Parse a JSON array of issues (id, title, labels, an optional assignee) from a string, ignoring unknown fields, then print the titles of unassigned issues labelled "bug".

## Hints

- Fields not listed in the struct are ignored by default.
- Use Option<String> for assignee.
- Filter with issue.assignee.is_none() && issue.labels.iter().any(|l| l == "bug").

## Explanation

Ignoring unknown fields means your code keeps working when the API adds new ones. Add #[serde(deny_unknown_fields)] instead when you want strictness, for example for configuration files.

## Checklist

- Parse a JSON array of issues (id, title, labels, an optional assignee) from a string, ignoring unknown fields
- An issue with an unknown field and no assignee still parses
- Print the titles of unassigned issues labelled "bug"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
