# Cost table for a feature you know

Pick a feature from one of your projects that stores and looks things up (a cache, a leaderboard, a job queue, a word index). Write a small table: each operation the feature performs, how often it happens, the collection you would use and the Big-O cost of that operation on it. Then name the one operation that would become the bottleneck at a million items and what you would change.

## Hints

- List operations first: insert, look up by key, remove oldest, list in order, find the top ten.
- The std::collections documentation has a cost table for every collection.
- The bottleneck is usually an O(n) operation inside a loop.

## Explanation

Being able to say which operation dominates, and what you would trade to fix it, is most of what data-structure interview questions are testing.

## Checklist

- Each operation has a collection and a Big-O cost
- The frequent operations are identified
- One bottleneck at scale is named with a concrete change
