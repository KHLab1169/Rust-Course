fn case_id(classname: Option<&str>, name: &str) -> String {
    let class = classname.unwrap_or("<no class>");
    let name = name.split(" (attempt").next().unwrap().trim();      // some runners suffix retries
    format!("{class}::{name}")
}

fn main() {
    let seen = [
        (Some("tests.test_login"), "test_valid_password"),
        (Some("tests.test_login"), "test_valid_password (attempt 2)"),
        (Some("tests.test_admin"), "test_valid_password"),
        (None, "smoke"),
    ];
    for (class, name) in seen {
        println!("{:<32} {:<36} -> {}", format!("{class:?}"), name, case_id(class, name));
    }
}