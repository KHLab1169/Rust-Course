# Conversion and comparison traits

From and Into, TryFrom for fallible conversions, AsRef for flexible parameters, Default, FromStr for parse, and deriving or implementing PartialEq, Eq, PartialOrd, Ord and Hash correctly.

## Idea

A handful of standard traits make your types feel native. **`From`/`Into`** express infallible conversions: implement `From<A> for B` and you get `Into<B> for A` for free, plus `?` conversions for errors. **`TryFrom`/`TryInto`** are the fallible versions, returning a `Result` (`u8::try_from(300)` fails). **`FromStr`** powers `"1.2.3".parse::<Version>()`. **`Display`** gives `{}` and `to_string()`. **`Default`** provides a sensible starting value (derivable), used by `..Default::default()` in struct literals and by `unwrap_or_default`.

**`AsRef<T>`** makes parameters flexible: `fn open(path: impl AsRef<Path>)` accepts `&str`, `String`, `PathBuf` and `&Path`, which is how std's file functions work. **`Borrow`** is similar but promises equal hashing and ordering, which is why a `HashMap<String, V>` can be looked up with a `&str`.

For comparisons: **`PartialEq`/`Eq`** (equality; Eq means it is reflexive, which floats are not because NaN ≠ NaN), **`PartialOrd`/`Ord`** (ordering; Ord is total and required by sort and BTreeMap). Derived comparisons go field by field in declaration order, so ordering fields from most to least significant (major, minor, patch) gives correct semantics for free.

## How

- `impl From<A> for B` (gives `Into`); `TryFrom` for fallible conversions.
- `impl FromStr` for `.parse()`; `impl Display` for `{}`.
- `#[derive(Default)]` or impl it; `..Default::default()`.
- Parameters: `impl AsRef<str>`, `impl AsRef<Path>`, `impl Into<String>`.
- Derive `PartialEq, Eq, PartialOrd, Ord, Hash`; field order decides ordering.

## Common mistakes

**Inherent `from_string` methods instead of `FromStr`.** Implement the trait so `.parse()` works.

**Implementing `Into` directly.** Implement `From`; you get `Into` for free.

**Deriving `Ord` with fields in the wrong order.** Comparison follows declaration order.

## Key points

- `From`/`Into` and `TryFrom` for conversions; `FromStr` for parsing.
- `Display` and `Default` make types friendly to std.
- `AsRef`/`Into` parameters accept many argument types.
- Derived comparisons follow field order; floats are only Partial.
