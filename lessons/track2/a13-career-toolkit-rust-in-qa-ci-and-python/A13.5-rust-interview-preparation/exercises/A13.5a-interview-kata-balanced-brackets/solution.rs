pub fn first_error(s: &str) -> Option<usize> {
    let mut stack = Vec::new();
    let mut count = 0;
    for (i, c) in s.chars().enumerate() {
        count = i + 1;
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let expected = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if stack.pop() != Some(expected) {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    if stack.is_empty() { None } else { Some(count) }
}

pub fn is_balanced(s: &str) -> bool {
    first_error(s).is_none()
}