struct User {
    email: Option<String>,
}

fn find(id: u32) -> Option<User> {
    (id == 1).then(|| User { email: Some("noor@example.com".into()) })
}

fn notify(email: &str) {
    println!("notifying {email}");
}

fn main() {
    let id = 1;
    if let Some(user) = find(id)
        && let Some(email) = user.email
        && email.ends_with("@example.com")
    {
        notify(&email);
    }
}