# Write the workflow for one of your repositories

Add .github/workflows/ci.yml to your minigrep repository (or any Rust project of yours). It should check formatting, run clippy with warnings as errors, and run the tests on Linux, macOS and Windows, with dependency caching. Push it, open a pull request with a deliberate clippy warning, and watch the check fail.

## Hints

- Use dtolnay/rust-toolchain@stable with components: clippy, rustfmt.
- A matrix of os: [ubuntu-latest, macos-latest, windows-latest] runs the job three times.
- Swatinem/rust-cache@v2 caches the target folder and registry between runs.

## Explanation

Running fmt and clippy once on Linux and tests on all three systems keeps CI fast while still catching platform differences (paths, line endings). fail-fast: false lets every platform finish, so one failure doesn't hide another. Then make both jobs required status checks in the repository's branch protection settings, so nothing merges red.

## Checklist

- The workflow runs on pull requests and on pushes to main
- cargo fmt --check and cargo clippy -- -D warnings both run
- Tests run on Linux, macOS and Windows
- You saw the check fail on a pull request with a warning, then pass after the fix
- The checks are required before merging
