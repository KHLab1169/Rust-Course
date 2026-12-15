# Your own trait with an associated type

Implement a Repository trait with associated types for an in-memory UserRepo with u32 ids, and write a generic add_all that works for any Repository.

Specification:
- trait Repository { type Item; type Id; fn get(&self, id: &Self::Id) -> Option<&Self::Item>; fn add(&mut self, item: Self::Item) -> Self::Id; } is written for you, with User { name } and UserRepo { users: HashMap<u32, User>, next_id: u32 }.
- impl Repository for UserRepo, with type Item = User and type Id = u32. add stores the user and returns its new id: 1 for the first user, then 2, 3 and so on. get returns the user with that id, or None.
- fn add_all<R: Repository>(repo: &mut R, items: Vec<R::Item>) -> Vec<R::Id> adds the items in order and returns their ids in the same order.

Examples:
- add_all on an empty UserRepo with Ada and Linus returns [1, 2], and get(&2) is Linus.

Edge cases: get of an id that was never given out is None. add_all of an empty Vec returns no ids.

## Hints

- The implementation sets type Item = User; type Id = u32;
- In add, increase next_id first, then insert under it, so the first id is 1.
- add_all maps each item through repo.add.

## Explanation

Associated types say each repository has exactly one item and id type, so callers write R::Item instead of threading extra generic parameters everywhere. A database-backed repository could implement the same trait, and tests could use the in-memory one.
