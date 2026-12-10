$ tree src
src
├── front_of_house
│   └── hosting.rs
├── front_of_house.rs
└── lib.rs
$ cat src/lib.rs
mod front_of_house;                 // contents in src/front_of_house.rs

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() -> String {
    hosting::add_to_waitlist("Ada")
}
$ cat src/front_of_house.rs
pub mod hosting;                    // contents in src/front_of_house/hosting.rs
$ cat src/front_of_house/hosting.rs
pub fn add_to_waitlist(name: &str) -> String {
    format!("{name} is on the waitlist")
}
$ cargo test --quiet --doc 2>/dev/null; cargo build --quiet && echo "builds"
builds