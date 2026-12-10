# Async or threads

For each workload decide async or threads and write one sentence why. (1) Resize 10,000 images. (2) Serve 5,000 idle websocket connections. (3) Call 200 REST endpoints. (4) Compress a 10 GB file while keeping a UI responsive.

## Hints

- Is the time spent computing or waiting?
- Async tasks are cheap; threads use real CPU cores in parallel.
- Mixing is fine, spawn_blocking runs blocking work from async code.

## Explanation

The book's own summary is that threads suit parallel computation and async suits concurrent waiting, and many real programs use both together.

## Checklist

- For each workload decide async or threads and write one sentence why
- (1) Resize 10,000 images
- (2) Serve 5,000 idle websocket connections
- (3) Call 200 REST endpoints
- (4) Compress a 10 GB file while keeping a UI responsive
- You could explain each point out loud to someone else
