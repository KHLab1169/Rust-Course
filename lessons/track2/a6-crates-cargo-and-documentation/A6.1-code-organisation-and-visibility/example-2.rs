mod app {
    pub mod db {
        pub(super) fn wipe() -> &'static str {
            "wiped"
        }
    }
}

fn main() {
    println!("{}", app::db::wipe());
}