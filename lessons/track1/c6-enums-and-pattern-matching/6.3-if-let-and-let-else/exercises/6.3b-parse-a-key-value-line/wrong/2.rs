#[allow(clippy::question_mark)] // ? for Option comes in chapter 9; this practises let...else
fn parse_line(line: &str) -> Option<(String, i32)> {
    let Some((key, value)) = line.split_once('=') else {
        return None;
    };
    let Ok(n) = value.trim().parse::<i32>() else {
        return Some((key.trim().to_string(), 0));
    };
    Some((key.trim().to_string(), n))
}

fn main() {
    println!("{:?}", parse_line("timeout = 30"));
    println!("{:?}", parse_line("no equals sign"));
}
