# Practice: Settings from flags and environment

Write ignore_case(args, env) that decides case sensitivity from a flag or an environment variable, with the environment passed in so it can be tested.

Specification:
- args: &[&str]; env: &HashMap<String, String> standing in for std::env::vars().
- The flag --ignore-case turns it on and --case-sensitive turns it off; a flag always beats the environment, and the last flag wins.
- Without a flag, IGNORE_CASE set to anything except "0" or "" turns it on.
- Otherwise false.

Examples:
- ignore_case(&["q", "f"], env with IGNORE_CASE=1) is true
- ignore_case(&["--case-sensitive"], env with IGNORE_CASE=1) is false

Edge cases: IGNORE_CASE=0 counts as off.

## Hints

- Walk every argument and remember the latest flag in an Option<bool>: a later flag simply overwrites an earlier one.
- If a flag was found, it decides. Otherwise look at env.get("IGNORE_CASE"), which is an Option.
- Some(v) is on unless v is "0" or empty; None is off.

## Explanation

Passing the environment as a map makes every combination testable without changing the real environment, which would be shared between tests running in parallel. The precedence rule (flag, then environment, then default) is spelled out in one expression.
