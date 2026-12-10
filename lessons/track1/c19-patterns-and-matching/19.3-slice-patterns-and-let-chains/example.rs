fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "empty".into(),
        [x] => format!("one item: {x}"),
        [first, .., last] if first == last => format!("starts and ends with {first}"),
        [first, rest @ ..] => format!("{first} then {} more", rest.len()),
    }
}

fn main() {
    for xs in [&[][..], &[7], &[1, 2, 1], &[4, 5, 6, 7]] {
        println!("{}", describe(xs));
    }

    let input = Some("42");
    if let Some(s) = input && let Ok(n) = s.parse::<i32>() && n > 10 {
        println!("got a big number: {n}");
    }

    let c = 'q';
    println!("{}", matches!(c, 'a'..='z' | 'A'..='Z'));
}