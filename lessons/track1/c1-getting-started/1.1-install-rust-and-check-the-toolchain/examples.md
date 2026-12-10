# Examples for 1.1

## Worked example: Checking your installation

rustup is the installer and version manager, rustc is the compiler and cargo is the build tool and package manager. All three come in one install. On Windows, rustup also asks you to install the Visual Studio C++ build tools, which Rust needs to link programs.

## Example 1: Checking an installation

Each tool reports its version and release date; rustc and cargo are released together. The active toolchain is "stable" for this machine's platform, and `rustup update` keeps it current. These lines were recorded on a real machine; your versions will be the same or newer.
