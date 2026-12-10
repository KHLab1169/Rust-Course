fn describe(nums: &[i32]) -> String {
    match nums {
        [] => "empty".into(),
        [one] => format!("just {one}"),
        [first, second] => format!("a pair: {first} and {second}"),
        [first, .., last] if first == last => format!("{} items, same at both ends ({first})", nums.len()),
        [first, middle @ .., last] => format!("{first}..{last} with {} in the middle", middle.len()),
    }
}

fn sum(nums: &[i32]) -> i32 {
    match nums {
        [] => 0,
        [head, tail @ ..] => head + sum(tail),
    }
}

fn command(input: &str) -> String {
    let words: Vec<&str> = input.split_whitespace().collect();
    match words.as_slice() {
        ["go", direction] => format!("going {direction}"),
        ["take", item, "from", place] => format!("taking {item} from the {place}"),
        ["say", rest @ ..] if !rest.is_empty() => format!("saying {:?}", rest.join(" ")),
        _ => format!("unknown command {input:?}"),
    }
}

struct User {
    name: &'static str,
    active: bool,
    email: Option<&'static str>,
}

fn main() {
    for list in [&[][..], &[7], &[1, 2], &[4, 9, 4], &[1, 2, 3, 4, 5]] {
        println!("{}", describe(list));
    }
    println!("recursive sum: {}", sum(&[1, 2, 3, 4]));
    for c in ["go north", "take lamp from table", "say hello there", "dance"] {
        println!("{}", command(c));
    }

    let users = [User { name: "ada", active: true, email: Some("ada@example.com") },
                 User { name: "ben", active: false, email: Some("ben@example.com") },
                 User { name: "cy", active: true, email: None }];
    for u in &users {
        if u.active && let Some(email) = u.email && email.ends_with("@example.com") {
            println!("emailing {} at {email}", u.name);
        }
    }
    let identifier_chars = "snake_case_42".chars().filter(|c| matches!(c, 'a'..='z' | '0'..='9' | '_')).count();
    println!("{identifier_chars} valid identifier characters; is the first a letter? {}", matches!("snake".chars().next(), Some(c) if c.is_alphabetic()));
}