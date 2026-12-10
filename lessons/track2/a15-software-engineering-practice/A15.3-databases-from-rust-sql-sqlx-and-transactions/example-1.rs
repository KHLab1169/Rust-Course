fn unsafe_query(name: &str) -> String {
    format!("SELECT * FROM staff WHERE name = '{name}'")
}

fn safe_query(name: &str) -> (String, Vec<String>) {
    ("SELECT * FROM staff WHERE name = ?1".to_string(), vec![name.to_string()])
}

fn main() {
    for name in ["Ada", "x' OR '1'='1", "x'; DROP TABLE staff;--"] {
        println!("input {name:?}");
        println!("  formatted:    {}", unsafe_query(name));
        let (sql, params) = safe_query(name);
        println!("  parameterised: {sql}   params={params:?}");
    }
}