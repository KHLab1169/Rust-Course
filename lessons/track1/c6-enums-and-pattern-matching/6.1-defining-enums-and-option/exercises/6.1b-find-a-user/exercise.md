# Find a user

Write find_age(name) that knows three people's ages and returns None for anyone else.

Specification:
- name is a &str; return an Option<u32>.
- The known people are "ada", aged 36, "grace", aged 85, and "linus", aged 56. Names are written in lower case.
- main is written for you: it prints the result for a known and an unknown name.

Examples:
- find_age("grace") returns Some(85)
- find_age("nobody") returns None

Edge cases: find_age("") returns None.

## Hints

- match works on &str: one arm per name, "ada" => Some(36), and so on.
- The last arm, _ => None, catches everyone else.
- None isn't zero: an unknown person has no age at all.

## Explanation

Option makes "not found" part of the type, so the caller can't use the age without deciding what to do when there isn't one. Returning 0 for an unknown name would look like a real age and silently end up in averages and reports.
