# Shut down after N requests

Make your server accept an optional command-line argument for how many requests to serve before shutting down, and print a summary line with the count when it exits.

## Hints

- let limit: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
- listener.incoming().take(limit) ends the loop after limit connections.
- The pool's Drop runs at the end of main and joins the workers.

## Explanation

Because cleanup lives in Drop, any way out of main (the loop ending, an early return, even a panic that unwinds) still shuts the workers down properly.

## Checklist

- Make your server accept an optional command-line argument for how many requests to serve before shutting down, and print a summary line with the count when it exits
- You could explain each point out loud to someone else
