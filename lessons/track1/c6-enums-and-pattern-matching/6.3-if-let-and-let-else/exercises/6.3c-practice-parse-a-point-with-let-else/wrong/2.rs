#[allow(clippy::question_mark)] // chapter 9's ? operator will shorten the first let...else
fn parse_point(s: &str) -> Option<(i32, i32)> {
    let Some((left, right)) = s.split_once(',') else {
        return None;
    };
    let Ok(x) = left.trim().parse() else {
        return None;
    };
    let y = right.trim().parse().unwrap_or(0);
    Some((x, y))
}
