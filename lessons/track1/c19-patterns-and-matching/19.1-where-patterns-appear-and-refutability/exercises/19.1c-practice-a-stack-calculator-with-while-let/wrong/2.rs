pub fn eval_rpn(expr: &str) -> Option<i64> {
    let mut stack: Vec<i64> = Vec::new();
    for token in expr.split_whitespace() {
        if let Ok(n) = token.parse() {
            stack.push(n);
            continue;
        }
        let (Some(b), Some(a)) = (stack.pop(), stack.pop()) else {
            return None;
        };
        let value = match token {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => a.checked_div(b)?,
            _ => return None,
        };
        stack.push(value);
    }
    match stack[..] {
        [.., result] => Some(result),
        _ => None,
    }
}
