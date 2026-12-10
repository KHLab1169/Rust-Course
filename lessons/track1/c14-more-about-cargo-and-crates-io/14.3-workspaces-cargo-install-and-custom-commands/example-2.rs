mod add_one {
    // add_one/src/lib.rs in the workspace
    pub fn add_one(x: i32) -> i32 {
        x + 1
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn adds() {
            assert_eq!(super::add_one(2), 3);
        }
    }
}

mod add_two {
    // a third member, add_two/src/lib.rs, that reuses add_one
    pub fn add_two(x: i32) -> i32 {
        crate::add_one::add_one(crate::add_one::add_one(x))
    }
}

fn main() {
    // adder/src/main.rs
    println!("10 plus one is {}", add_one::add_one(10));
    println!("10 plus two is {}", add_two::add_two(10));
}