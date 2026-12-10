# Examples for W1.3

## Worked example: A small, secure container image

The two-stage build compiles in a full Rust image, then copies only the binary into a tiny distroless image with no shell and a non-root user, which shrinks the attack surface and the download size. --locked makes the build use exactly the versions in Cargo.lock.

## Example 1: Configuration from the environment, validated at start-up

With no variables set, every setting took a sensible default; in a container, the variables override them. Invalid values produce one precise message naming the variable, so a misconfigured deployment fails immediately at start-up instead of misbehaving later. Taking the variables as an iterator (`std::env::vars()` in production) makes the loader testable without touching the real environment.

## Example 2: Graceful shutdown lets in-flight requests finish

Shutdown was requested 50 ms into a 300 ms request, yet the client still received "report ready": the server stopped accepting connections but waited for the in-flight request before exiting. After that, a new request failed to connect. Without graceful shutdown, every deployment would cut off requests in progress.
