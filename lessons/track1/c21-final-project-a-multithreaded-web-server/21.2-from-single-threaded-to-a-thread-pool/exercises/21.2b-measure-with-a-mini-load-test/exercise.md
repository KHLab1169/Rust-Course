# Measure with a mini load test

Write a separate Rust program that opens 20 TCP connections at once to your server (one thread each), requests /, and reports the slowest response time. Compare a pool of 1 thread with a pool of 4 while one /sleep request is running.

## Hints

- In each thread: TcpStream::connect("127.0.0.1:7878"), write "GET / HTTP/1.1\r\n\r\n", then read_to_string.
- Time each request with Instant::now() and send the duration back through a channel.
- Take the maximum of the collected durations.

## Explanation

With one worker busy on /sleep, every request waits about five seconds; with four, most return in milliseconds. You have just built a tiny load-testing tool, and Track 3 turns this idea into a full portfolio project.

## Checklist

- Write a separate Rust program that opens 20 TCP connections at once to your server (one thread each), requests /, and reports the slowest response time
- All 20 requests get a reply, and the slowest time is printed
- With one worker the slowest time is about the length of the /sleep request, and with four it is far shorter
- Compare a pool of 1 thread with a pool of 4 while one /sleep request is running
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
