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
        todo!()
    }
    fn add(&mut self, item: User) -> u32 {
        todo!()
    }
}

fn add_all<R: Repository>(repo: &mut R, items: Vec<R::Item>) -> Vec<R::Id> {
    todo!()
}

fn main() {
    let mut repo = UserRepo::default();
    let ids = add_all(&mut repo, vec![User { name: "Ada".into() }, User { name: "Linus".into() }]);
    println!("{ids:?} {:?}", repo.get(&ids[1]));
}
