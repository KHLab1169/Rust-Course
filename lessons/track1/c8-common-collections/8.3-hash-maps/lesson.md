# Hash maps

Create and fill a HashMap, read with get, iterate, ownership of inserted keys and values, overwriting, and the entry API for insert-if-missing and update-in-place.

## Idea

**`HashMap<K, V>`** stores values by key, with fast lookup, insertion and removal (average constant time). Create one with `HashMap::new()` (it is not in the prelude: `use std::collections::HashMap;`), add with `insert`, and read with `get`, which returns `Option<&V>` because the key might be missing. Iterating gives `(key, value)` pairs in an **arbitrary order** that can differ between runs; sort the keys (or use a `BTreeMap`) when order matters.

Ownership applies: inserting a `String` key or value **moves** it into the map, while `Copy` values are copied. `insert` on an existing key **overwrites** the old value and returns it.

The **entry API** handles the common "update or insert" pattern in one lookup. `map.entry(key).or_insert(default)` returns a mutable reference to the value, inserting the default first if the key was missing. Word counting becomes `*counts.entry(word).or_insert(0) += 1;`. Variants: `or_insert_with(|| expensive())` computes the default only when needed, `or_default()` uses the type's default, and `and_modify(|v| ...)` changes an existing value. Keys must implement `Eq` and `Hash`: strings, integers, tuples of them, and your own types with `#[derive(PartialEq, Eq, Hash)]`.

## How

- `use std::collections::HashMap;` `let mut m = HashMap::new();`.
- `insert(k, v)` (returns the old value), `get(&k)` → Option, `contains_key`, `remove`.
- Iterate `for (k, v) in &m`: order is arbitrary; sort for stable output.
- Entry API: `*m.entry(k).or_insert(0) += 1`, `.or_default()`, `.and_modify(...)`.
- Keys need `Eq + Hash`; inserted Strings are moved in.
- `HashSet<T>` is the same idea with keys only, for remembering what you have seen: `use std::collections::HashSet;`, then `seen.insert(x)` returns true only the first time `x` goes in, and `seen.contains(&x)` checks for it.

## Common mistakes

**Relying on HashMap iteration order.** It is arbitrary and changes between runs. Sort, or use BTreeMap.

**`if map.contains_key(k) { ... } else { insert }`.** Two lookups and clumsy code. Use the entry API.

**Expecting to use a String after inserting it.** The map took ownership.

## Key points

- `HashMap<K, V>` maps keys to values with fast average lookups.
- `get` returns an Option; `insert` overwrites and returns the old value.
- The entry API updates or inserts in one lookup.
- Iteration order is arbitrary; inserted owned values move into the map.
