# Configuration from the environment

Complete Config::from_env, which turns environment variables (as a map, so it can be tested) into a typed Config, reporting every problem at once.

Rules, checked in this order:
- DATABASE_URL is required; surrounding spaces are trimmed. Missing or blank: "DATABASE_URL is required".
- PORT (default 8000) must be a whole number from 1 to 65535.
- WORKERS (default 2) must be a whole number from 1 to 64.
- For both: not a number gives "PORT must be a whole number, got \"http\"" (the value with {:?}); out of range gives "PORT must be between 1 and 65535, got 70000".
- DEBUG (default false) accepts 1, true, yes, on and 0, false, no, off in any letter case. Anything else: "DEBUG must be true or false, got \"maybe\"".
- Other variables are ignored.

Return Ok(Config) when there are no problems, otherwise Err with all the messages in order.

Example: DATABASE_URL=postgres://db/app and PORT=9090 give Config { database_url: "postgres://db/app", port: 9090, debug: false, workers: 2 }.

## Hints

- Keep a Vec<String> of problems and push to it; return Err(problems) only at the end.
- PORT and WORKERS follow the same rule: write one helper that takes the key, default and range and pushes a message when the value is wrong.
- Lower-case the trimmed DEBUG value and match on the accepted words with | patterns.

## Explanation

Checking every setting at start-up and returning all the problems together means one failed deploy shows the whole list. A typed Config (u16 for the port, bool for debug) keeps string parsing at the edge of the program, and taking a map instead of reading std::env directly makes the function testable. The envy, figment and config crates do this with serde; the rules here are the ones they implement.
