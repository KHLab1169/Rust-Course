# Design a URL shortener on one page

Design a URL shortener for 10 million new links a month and 100 reads for every write. On one page: 1. rough numbers (writes and reads per second on average and at a 5x peak, storage for five years at about 500 bytes a link); 2. a diagram in text of the components; 3. how short codes are made; 4. what you would cache and for how long; 5. the first bottleneck and what you would measure.

## Hints

- A month has about 2.6 million seconds; 10 million a month is about 4 writes a second.
- Reads dominate 100 to 1, so design the read path first: cache, then database.
- A counter encoded in base 62 gives short, unique codes; seven characters cover 3.5 trillion links.

## Explanation

Nobody expects a junior engineer to design a global system. They expect questions, rough numbers, a clear diagram, one bottleneck and what you would measure.

## Checklist

- Requests per second and storage are estimated with the arithmetic shown
- A component diagram with a stateless app tier, cache and database
- A way to generate unique short codes
- A caching decision with a TTL and invalidation
- A named bottleneck and what to measure
