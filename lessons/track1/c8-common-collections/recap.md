# Recap: Common collections

## Summary

- Vec<T> is a growable list; push, pop, index with [] (panics) or get (Option), and loop with & or &mut.
- The borrow checker stops you from changing a vector while holding a reference into it.
- String is UTF-8; build with push_str, + or format!, and work with chars() or bytes() instead of indexes.
- HashMap<K, V> maps keys to values; inserting moves owned keys and values in.
- The entry API (or_insert, or_default) handles insert-if-missing and update in one lookup.

## Functions

| Call | What it does |
| --- | --- |
| vec![1, 2, 3] / Vec::new() | Create a vector. |
| v.push(x) / v.pop() | Add to or remove from the end. |
| v.get(i) | Read without panicking; returns Option. |
| s.chars() / s.bytes() | Iterate over characters or bytes. |
| format!("{a}-{b}") | Build a String without taking ownership. |
| map.entry(k).or_insert(v) | Get a mutable reference, inserting v if missing. |
| map.get(&k) / map.contains_key(&k) | Look up a key. |

## Next

Chapter 9 shows how Rust handles errors, with panic! for bugs and Result for problems you can recover from.
