fn is_balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let expected = match c { ')' => '(', ']' => '[', _ => '{' };
                if stack.pop() != Some(expected) {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.is_empty()
}

fn main() {
    println!("{}", is_balanced("fn main() { let v = vec![1, (2 + 3)]; }"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cases() {
        assert!(is_balanced("([]{})"));
        assert!(!is_balanced("(]"));
        assert!(!is_balanced("(("));
        assert!(is_balanced("no brackets"));
    }
}