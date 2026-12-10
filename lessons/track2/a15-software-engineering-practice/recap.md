# Recap: Software engineering practice

## Summary

- Choose collections by cost: Vec by default, VecDeque for queues, HashMap for lookups, BTreeMap for ordered keys, BinaryHeap for the largest first.
- Option<Box<Node>> is the safe nullable pointer; take() moves a node out; Vec usually beats a linked list.
- Send values as query parameters, validate identifiers, and put related writes in a transaction that rolls back on drop.
- Read settings into a typed struct at start-up and report every problem at once; log with levels and fields.
- Ship a small image with a multi-stage Dockerfile; keep pull requests small, messages clear and review comments labelled.
- Design from rough numbers: stateless app servers, a database, a cache with invalidation, and queues with idempotent jobs.

## Functions

| Call | What it does |
| --- | --- |
| BinaryHeap::push / pop | Largest item first, O(log n). |
| BTreeMap::range(a..b) | Sorted keys in a range. |
| slice.binary_search(&x) | Ok(index) or Err(insert position) in a sorted slice. |
| Option::take() | Move the value out and leave None. |
| conn.transaction()? ... tx.commit()? | All-or-nothing writes; rollback on drop. |
| tracing::info!(field, "message") | A log event with a field. |
| #[tracing::instrument] | A span around a function call. |

## Next

Add a Dockerfile, CI and a short design note to one Track 3 project, then finish with the career toolkit.
