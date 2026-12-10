pub fn classify(n: i32) -> String {
    match n {
        i32::MIN..=-1 => String::from("negative"),
        0 => String::from("zero"),
        small @ 1..=12 => format!("small {small}"),
        13..=19 if n % 2 == 0 => String::from("even teen"),
        13..=19 => String::from("odd teen"),
        _ => String::from("big"),
    }
}

pub fn describe_point(p: (i32, i32)) -> &'static str {
    match p {
        (0, 0) => "origin",
        (_, 0) => "on the x axis",
        (0, _) => "on the y axis",
        (x, y) if x == y => "on the diagonal",
        _ => "elsewhere",
    }
}
