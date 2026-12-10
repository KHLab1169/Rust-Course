# Examples for A15.5

## Worked example: A multi-stage Dockerfile for a Rust service

The build stage needs the compiler; the final image needs only the binary, so the shipped image is tens of megabytes instead of gigabytes and has far less in it to attack. Building a dummy main.rs first caches the dependency compile, the slow part; cargo-chef automates that trick. A fully static binary (target x86_64-unknown-linux-musl) can even run FROM scratch.

## Example 1: Picking the next version from commit messages

This is the rule release-plz and semantic-release apply: fixes bump the patch, features the minor, and breaking changes the major. Cargo treats 0.x versions specially (0.9 to 0.10 is already a breaking change), which is why the breaking change bumps the minor version before 1.0. Consistent commit messages are what make the automation possible.

## Example 2: A tiny CI gate: run each check, report all failures

CI runs every check and reports all failures, not just the first, so the author fixes everything in one round. With branch protection, "blocked" literally means the merge button is disabled until the checks are green, which is how teams keep main always releasable.
