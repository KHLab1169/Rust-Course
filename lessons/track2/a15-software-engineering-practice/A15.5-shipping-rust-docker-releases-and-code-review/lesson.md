# Shipping Rust: Docker, releases and code review

Build a small container image with a multi-stage Dockerfile, cut a release with CI, and work through pull requests: commit messages, review comments and merge conflicts.

## Idea

Shipping a Rust service usually means a **container image**. A **multi-stage Dockerfile** builds in an image that has the full toolchain and copies only the finished binary into a small runtime image (debian-slim, distroless, or `scratch` for a static musl build), so what you ship is tens of megabytes with very little inside to attack. Cache the slow dependency build by copying `Cargo.toml` and `Cargo.lock` first (cargo-chef automates this), run as a non-root user, and pass configuration in at run time.

**CI** checks every change before it merges: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and often `cargo deny` or `cargo audit` for dependency problems. A **release** is a tagged version: tools like release-plz or cargo-release bump the version from conventional commit messages, write the changelog and publish crates or images. **CD** then rolls the new image out gradually behind health checks and rolls back if they fail.

All of this runs through **pull requests**. Keep branches short-lived and changes small, write commit subjects in the imperative ("fix: reject empty shift names") with a body that says why, and describe in the PR what changed and how you tested it. Reviewers check correctness and tests first, then naming and structure, and label how serious each comment is; authors reply to every comment and keep the conversation about the code. Branch protection (required review, green CI) turns the habits into rules.

## How

- Multi-stage Dockerfile: build with `rust:<version>`, run from a slim or scratch image, as a non-root user.
- Copy `Cargo.toml`/`Cargo.lock` and build dependencies before copying `src/` (or use cargo-chef).
- CI: fmt, clippy with `-D warnings`, tests, and a dependency audit, on every pull request.
- Versions follow SemVer; conventional commits let tools pick the next version and write the changelog.
- Small pull requests; review comments labelled blocking, suggestion, question or nit.

## Common mistakes

**Shipping the build image.** It is over a gigabyte and full of tools; copy only the binary.

**Copying `src/` before building dependencies.** Every code change recompiles everything.

**Huge pull requests.** They get skimmed, and bugs get through.

**Ignoring clippy warnings in CI.** Use `-D warnings` so they block the merge.

## Key points

- Multi-stage builds ship only the binary.
- CI runs fmt, clippy, tests and audits on every pull request.
- Conventional commits drive SemVer bumps and changelogs.
- Small PRs and labelled review comments keep quality high.
