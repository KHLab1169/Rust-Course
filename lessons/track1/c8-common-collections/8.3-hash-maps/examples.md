# Examples for 8.3

## Worked example: Word counts with entry

Inserting a String key moves it into the map. entry returns a handle to the slot for that key, and or_insert gives back a mutable reference to the value, which is why *... += 1 works. HashMap does not keep any order, so sort when you need one.

## Example 1: Word counts with entry, sorted for stable output

The entry API inserted 0 for new words and incremented in a single lookup. Results were collected and sorted before printing, because HashMap iteration order is arbitrary. `insert` on an existing key returned the old value; `get_mut` gave a mutable reference to tea's count, while cake did not exist so `or_insert` added it. `or_default` created an empty Vec for each new initial.

## Example 2: The map owns what you insert

`insert` moved both Strings into the map, so `country` can no longer be used, and the compiler points at the move. Inserting clones, inserting references (`&str` keys that live long enough), or reading the key back from the map are the usual fixes.
