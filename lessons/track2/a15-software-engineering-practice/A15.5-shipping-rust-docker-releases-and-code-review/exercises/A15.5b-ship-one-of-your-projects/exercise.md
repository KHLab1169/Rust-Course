# Ship one of your projects

Take a Track 3 project (or any binary crate of yours). 1. Write a multi-stage Dockerfile, build it and note the image size. 2. Add a GitHub Actions workflow that runs cargo fmt --check, cargo clippy -- -D warnings and cargo test on every pull request. 3. Open a pull request with one small change, using a commit message in the form 'type(scope): summary', and review it yourself with at least four comments labelled blocking, suggestion, question or praise. Merge it when CI is green.

## Hints

- Use the Dockerfile from the worked example and change the binary name.
- dtolnay/rust-toolchain and Swatinem/rust-cache are the usual actions for Rust CI.
- Review the diff as if a colleague wrote it: correctness and tests first, then naming.

## Explanation

A project with a container image, green CI and a reviewed pull-request history shows an employer how you would work on their team, not only that you can write Rust.

## Checklist

- A multi-stage Dockerfile that builds, with the image size noted
- CI runs fmt, clippy and tests on pull requests
- A pull request with a conventional commit message
- At least four labelled review comments, addressed before merging
