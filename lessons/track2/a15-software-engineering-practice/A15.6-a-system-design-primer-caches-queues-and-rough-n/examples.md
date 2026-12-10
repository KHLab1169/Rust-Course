# Examples for A15.6

## Worked example: Cache-aside, and why invalidation matters

Cache-aside is the pattern used with Redis and with in-process caches such as moka: read the cache, fall back to the database on a miss, and delete the entry when the data changes. A hundred reads cost one query, and at a 90% hit rate reads are about eight times faster while the database sees a tenth of the traffic. Leave out the remove call and users see stale data, the classic caching bug.

## Example 1: Back-of-the-envelope numbers for a service

Fifteen million requests a day sounds big but is under 200 a second on average, and a Rust server measured at 800 per second covers the peak with two machines and a spare. The cache table shows why the last few percent of hit rate matter: going from 90% to 99% cuts database traffic tenfold again.

## Example 2: A token-bucket rate limiter

The bucket holds up to five tokens and refills two per second: a burst of eight at once lets five through, then requests are allowed as tokens trickle back. By t=3.0 it has refilled to four tokens, so four of the five requests pass and the fifth is refused. This is the algorithm behind most API rate limits; tower and governor provide it as middleware for axum and other Rust services.
