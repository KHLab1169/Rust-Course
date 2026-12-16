# Release it

Tag a v0.1.0 release, add a release workflow that builds binaries for Linux, macOS and Windows and attaches them to the GitHub release, and write the two CV bullets with your measured numbers.

## Hints

- Trigger the workflow on push of tags matching v*.
- The workflow needs permissions: contents: write, and the release has to exist before anything is attached to it.
- Build with cargo build --release --target for each platform, or use a ready-made action such as taiki-e/upload-rust-binary-action.
- Measure your tool against a local axum server (Track 2, A12) to get honest numbers for the CV.

## Explanation

Downloadable binaries let reviewers try your tool in seconds without installing Rust. Real, measured numbers on the CV are far more convincing than adjectives.

## Checklist

- Tag a v0.1.0 release, add a release workflow that builds binaries for Linux, macOS and Windows and attaches them to the GitHub release, and write the two CV bullets with your measured numbers
- You could explain each point out loud to someone else
