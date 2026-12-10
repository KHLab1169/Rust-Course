# Examples for A13.1

## Worked example: Summarise cargo test output for a CI report

cargo test prints one result line per test binary (unit tests, each integration test file, doc tests), so a report has to add them up. In CI you'd normally let the job's exit code decide pass or fail; a summary like this is for the human reading the run, or for posting to a chat channel.

## Example 1: Decide which checks a change needs

Path filters like this (GitHub's `paths:` and `paths-ignore:` keys do the same declaratively) keep CI fast on documentation changes. Notice that any change to the workflow files themselves runs everything: a CI change must prove it still works.

## Example 2: A pre-push check that mirrors CI

Save the real version as a Git pre-push hook or a `cargo xtask` command so your machine runs exactly what CI runs. Keeping the list in one place means the local check and the pipeline can't drift apart.
