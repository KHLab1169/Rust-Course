use std::cell::RefCell;

thread_local! {
    static SPAN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn in_span<T>(fields: &str, f: impl FnOnce() -> T) -> T {
    SPAN.with(|s| s.borrow_mut().push(fields.to_string()));
    let out = f();
    SPAN.with(|s| s.borrow_mut().pop());
    out
}

fn event(level: &str, message: &str) {
    let context = SPAN.with(|s| s.borrow().join(" "));
    println!("{level:<5} [{context}] {message}");
}

fn load_user(id: u32) -> Option<&'static str> {
    in_span(&format!("user_id={id}"), || {
        event("DEBUG", "querying database");
        if id == 7 { Some("ada") } else { None }
    })
}

fn handle(request_id: &str, user: u32) {
    in_span(&format!("request_id={request_id}"), || {
        event("INFO", "request started");
        match load_user(user) {
            Some(name) => event("INFO", &format!("loaded {name}")),
            None => event("WARN", "user not found"),
        }
    });
}

fn main() {
    handle("r-101", 7);
    handle("r-102", 9);
}