struct User {
    email: Option<String>,
}

fn find(id: u32) -> Option<User> {
    match id {
        1 => Some(User { email: Some("noor@example.com".into()) }),
        2 => Some(User { email: None }),
        3 => Some(User { email: Some("sam@elsewhere.org".into()) }),
        _ => None,
    }
}

fn notify(email: &str) -> String {
    format!("notifying {email}")
}

fn notice_for(id: u32) -> Option<String> {
    if let Some(user) = find(id) {
        if let Some(email) = user.email {
            if email.ends_with("@example.com") {
                return Some(notify(&email));
            }
        }
    }
    None
}

fn main() {
    for id in 1..=4 {
        println!("{id}: {:?}", notice_for(id));
    }
}
