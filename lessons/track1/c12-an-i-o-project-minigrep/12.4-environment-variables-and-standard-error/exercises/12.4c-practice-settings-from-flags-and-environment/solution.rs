use std::collections::HashMap;

pub fn ignore_case(args: &[&str], env: &HashMap<String, String>) -> bool {
    let mut from_flag = None;
    for arg in args {
        if *arg == "--ignore-case" {
            from_flag = Some(true);
        }
        if *arg == "--case-sensitive" {
            from_flag = Some(false);
        }
    }
    match from_flag {
        Some(on) => on,
        None => match env.get("IGNORE_CASE") {
            Some(v) => v != "0" && !v.is_empty(),
            None => false,
        },
    }
}