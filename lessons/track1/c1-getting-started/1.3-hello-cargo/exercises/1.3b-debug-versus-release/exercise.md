# Debug versus release

Build the same project with cargo build and with cargo build --release. Find both programs inside the target folder and note the difference in file size.

## Hints

- The debug build goes to target/debug and the release build to target/release.
- On macOS and Linux, ls -l shows file sizes; on Windows, use dir.
- Debug builds keep extra information for debuggers, so they are usually bigger.

## Explanation

Debug builds compile quickly and are easy to step through in a debugger; release builds take longer to compile but run much faster. Always measure speed with a release build, a mistake many people make when they first compare Rust to other languages.

## Checklist

- Build the same project with cargo build and with cargo build --release
- Find both programs inside the target folder and note the difference in file size
- You could explain each point out loud to someone else
