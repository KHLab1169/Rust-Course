#[derive(Debug)]
enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}

impl Tree {
    fn insert(self, v: i32) -> Tree {
        match self {
            Tree::Leaf => Tree::Node(Box::new(Tree::Leaf), v, Box::new(Tree::Leaf)),
            Tree::Node(l, x, r) => {
                if v < x {
                    Tree::Node(Box::new(l.insert(v)), x, r)
                } else {
                    Tree::Node(l, x, Box::new(r.insert(v)))
                }
            }
        }
    }
    fn contains(&self, v: i32) -> bool {
        match self {
            Tree::Leaf => false,
            Tree::Node(l, x, r) => v == *x || if v < *x { l.contains(v) } else { r.contains(v) },
        }
    }
    fn to_vec(&self) -> Vec<i32> {
        match self {
            Tree::Leaf => vec![],
            Tree::Node(l, x, r) => {
                let mut out = vec![*x];
                out.extend(l.to_vec());
                out.extend(r.to_vec());
                out
            }
        }
    }
}

fn main() {
    let t = [5, 2, 8, 1, 9].into_iter().fold(Tree::Leaf, |t, v| t.insert(v));
    println!("{:?} has 8: {}", t.to_vec(), t.contains(8));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorted() {
        let t = [3, 1, 2].into_iter().fold(Tree::Leaf, |t, v| t.insert(v));
        assert_eq!(t.to_vec(), vec![1, 2, 3]);
        assert!(!t.contains(7));
    }
}
