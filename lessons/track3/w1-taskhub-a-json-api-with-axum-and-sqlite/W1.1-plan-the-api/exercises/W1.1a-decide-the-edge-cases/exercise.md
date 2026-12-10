# Decide the edge cases

For each route, list the edge cases and the exact status code you will return, including invalid JSON, unknown fields, a non-numeric id, a page beyond the end and a PATCH with an empty body.

## Hints

- axum rejects malformed JSON before your handler runs; decide whether to keep its default response.
- A page beyond the end is not an error; it is an empty list.
- A non-numeric id fails the Path extractor with 400.

## Explanation

Decisions like "a page past the end is an empty list" are what separate a polished API from a frustrating one, and they map directly onto test cases.

## Checklist

- For each route, list the edge cases and the exact status code you will return, including invalid JSON, unknown fields, a non-numeric id, a page beyond the end and a PATCH with an empty body
- You could explain each point out loud to someone else
