# Your own trait with an associated type

Define trait Repository { type Item; type Id; fn get(&self, id: &Self::Id) -> Option<&Self::Item>; fn add(&mut self, item: Self::Item) -> Self::Id; } and implement it for an in-memory UserRepo with u32 ids. Write a generic fn add_all<R: Repository>(repo: &mut R, items: Vec<R::Item>) -> Vec<R::Id>.

## Hints

- The implementation sets type Item = User; type Id = u32;
- Store users in a HashMap<u32, User> and keep a next_id counter.
- add_all maps each item through repo.add.

## Explanation

Associated types say each repository has exactly one item and id type, so callers write R::Item instead of threading extra generic parameters everywhere. A database-backed repository could implement the same trait, and tests could use the in-memory one.

## Checklist

- Define trait Repository { type Item; type Id; fn get(&self, id: &Self::Id) -> Option<&Self::Item>; fn add(&mut self, item: Self::Item) -> Self::Id; } and implement it for an in-memory UserRepo with u32 ids
- Write a generic fn add_all<R: Repository>(repo: &mut R, items: Vec<R::Item>) -> Vec<R::Id>
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
