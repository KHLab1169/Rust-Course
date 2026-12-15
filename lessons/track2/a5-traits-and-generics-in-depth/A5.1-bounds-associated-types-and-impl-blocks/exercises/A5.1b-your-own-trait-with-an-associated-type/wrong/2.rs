use std::collections::HashMap;

trait Repository {
    type Item;
    type Id;
    fn get(&self, id: &Self::Id) -> Option<&Self::Item>;
    fn add(&mut self, item: Self::Item) -> Self::Id;
}

#[derive(Debug, PartialEq)]
struct User { name: String }

#[derive(Default)]
struct UserRepo { users: HashMap<u32, User>, next_id: u32 }

impl Repository for UserRepo {
    type Item = User;
    type Id = u32;
    fn get(&self, id: &u32) -> Option<&User> {
        self.users.get(id)
    }
    fn add(&mut self, item: User) -> u32 {
        self.next_id += 1;
        self.users.insert(self.next_id, item);
        self.next_id
    }
}

fn add_all<R: Repository>(repo: &mut R, items: Vec<R::Item>) -> Vec<R::Id> {
    let mut ids: Vec<R::Id> = items.into_iter().map(|i| repo.add(i)).collect();
    ids.reverse();
    ids
}

fn main() {
    let mut repo = UserRepo::default();
    let ids = add_all(&mut repo, vec![User { name: "Ada".into() }, User { name: "Linus".into() }]);
    println!("{ids:?} {:?}", repo.get(&ids[1]));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stores() {
        let mut r = UserRepo::default();
        let id = r.add(User { name: "x".into() });
        assert_eq!(r.get(&id).unwrap().name, "x");
        assert!(r.get(&99).is_none());
    }
}
