# Iterators

The Iterator trait and next, iter, iter_mut and into_iter, consuming adaptors like sum and collect, iterator adaptors like map, filter, zip and enumerate, laziness, and implementing Iterator for your own type.

## Idea

An **iterator** produces a sequence of values one at a time. The `Iterator` trait requires one method, `next(&mut self) -> Option<Self::Item>`, returning `Some(item)` until the sequence is exhausted and then `None`. `for` loops call `next` for you. Collections offer three ways to iterate: `iter()` yields shared references, `iter_mut()` mutable references, and `into_iter()` owned values, consuming the collection.

Iterator methods come in two kinds. **Iterator adaptors** (`map`, `filter`, `enumerate`, `zip`, `skip`, `take`, `rev`, `chain`, `flat_map`...) wrap an iterator in a new one and are **lazy**: nothing happens until something consumes them, and the compiler warns about an unused adaptor chain. **Consuming adaptors** (`sum`, `count`, `collect`, `max`, `min_by_key`, `fold`, `any`, `all`, `find`, `position`...) call `next` until done and produce a result. `collect` can build a `Vec`, `String`, `HashMap` and more; tell it which with a type annotation or the turbofish (`collect::<Vec<_>>()`).

Chains of adaptors read like a description of the computation (`filter` the valid ones, `map` to prices, `sum`), and because of laziness and inlining they compile to code as fast as a hand-written loop. Your own types become iterators by implementing `next`, and then get every adaptor for free.

## How

- `iter()` → `&T`, `iter_mut()` → `&mut T`, `into_iter()` → `T`.
- Adaptors are lazy: `map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `rev`, `chain`, `flat_map`.
- Consumers: `sum`, `count`, `collect`, `fold`, `any`, `all`, `find`, `max_by_key`, `position`.
- `collect::<Vec<_>>()` or annotate the target type.
- Implement `Iterator` with `type Item` and `fn next` to get all adaptors.

## Common mistakes

**Building an adaptor chain and never consuming it.** Nothing runs; the compiler warns "iterators are lazy".

**`collect()` without saying what to build.** Annotate the type or use the turbofish.

**Index loops over vectors.** Iterator chains are clearer, safer and just as fast.

## Key points

- Iterators produce values through `next`; `for` loops use them.
- `iter`, `iter_mut` and `into_iter` borrow, mutably borrow or consume.
- Adaptors are lazy; consumers drive the iteration.
- Implementing `next` unlocks every adaptor; chains are zero-cost.
