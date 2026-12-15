#[derive(Debug)]
enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}

impl Tree {
    fn insert(self, v: i32) -> Tree {
        todo!()
    }

    fn contains(&self, v: i32) -> bool {
        todo!()
    }

    fn to_vec(&self) -> Vec<i32> {
        todo!()
    }
}

fn main() {
    let t = [5, 2, 8, 1, 9].into_iter().fold(Tree::Leaf, |t, v| t.insert(v));
    println!("{:?} has 8: {}", t.to_vec(), t.contains(8));
}
