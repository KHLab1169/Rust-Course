#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    active: bool,
    logins: u32,
}

fn new_user(name: String, email: String) -> User {
    User { name, email, active: true, logins: 0 }
}

fn deactivated(user: User) -> User {
    User { active: false, logins: 0, ..user }
}
