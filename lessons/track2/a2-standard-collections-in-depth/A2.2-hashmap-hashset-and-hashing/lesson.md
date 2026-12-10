# HashMap, HashSet and hashing

Using your own types as keys by deriving Hash and Eq, set operations with HashSet, and when hashing order and performance matter.

## Idea

`HashMap<K, V>` and `HashSet<T>` are hash tables: average O(1) insert, lookup and removal. Keys must implement **`Eq` and `Hash`**, and they must agree: values that are equal must hash the same. For your own types, `#[derive(PartialEq, Eq, Hash)]` gets this right automatically, hashing every field that equality compares; if you implement `PartialEq` by hand (say, case-insensitive), implement `Hash` consistently too, or lookups will silently fail.

**`HashSet`** stores unique values and supports set algebra: `union`, `intersection`, `difference` and `symmetric_difference` return iterators, and `is_subset`/`is_disjoint` answer relationship questions. Collecting into a HashSet is the idiomatic way to deduplicate.

Two properties matter in practice. **Iteration order is arbitrary** and differs between runs (std uses randomly seeded SipHash to resist hash-flooding attacks), so never depend on it: sort, or use `BTreeMap`/`BTreeSet`, or `IndexMap` (crate) when insertion order matters. And for performance-critical code with trusted keys, a faster non-cryptographic hasher (`rustc-hash`'s FxHashMap, `ahash`) can make maps noticeably quicker. The **entry API** remains the tool for update-or-insert.

## How

- `#[derive(PartialEq, Eq, Hash)]` for key types; keep manual Eq and Hash consistent.
- HashSet: `insert` returns false for duplicates; `union`, `intersection`, `difference`, `is_subset`.
- Never rely on iteration order; sort or use BTree collections.
- Entry API for counting and grouping.
- Faster hashers for trusted keys; default SipHash resists DoS.

## Common mistakes

**Depending on HashMap iteration order.** It changes between runs. Sort or use BTreeMap.

**Manual `PartialEq` without a matching `Hash`.** Lookups fail silently. Normalise and derive.

**Mutating a key's fields while it is in a map.** Its hash changes and it gets lost. Keys should be immutable.

## Key points

- Keys need consistent `Eq` and `Hash`; derive them.
- HashSet provides deduplication and set algebra.
- Iteration order is arbitrary; sort for stable output.
- Normalise data before hashing when equality is custom.
