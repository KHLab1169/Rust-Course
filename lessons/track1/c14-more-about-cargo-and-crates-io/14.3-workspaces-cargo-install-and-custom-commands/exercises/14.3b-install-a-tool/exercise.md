# Install a tool

Install a well-known tool with cargo install (for example ripgrep or cargo-watch), find where the binary went, and use it once. Note what it does in your notes.

## Hints

- Installed binaries go to ~/.cargo/bin (on Windows %USERPROFILE%\.cargo\bin).
- cargo install --list shows what you have installed.
- cargo watch -x test re-runs your tests whenever you save a file.

## Explanation

cargo install builds from source in release mode, so it takes a minute, but the result is a native program. Many everyday developer tools are distributed this way.

## Checklist

- Install a well-known tool with cargo install (for example ripgrep or cargo-watch), find where the binary went, and use it once
- Note what it does in your notes
- You could explain each point out loud to someone else
