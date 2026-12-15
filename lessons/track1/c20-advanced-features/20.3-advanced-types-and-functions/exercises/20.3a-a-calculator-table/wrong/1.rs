use std::collections::HashMap;

fn ops() -> HashMap<&'static str, fn(f64, f64) -> f64> {
    let mut m: HashMap<&'static str, fn(f64, f64) -> f64> = HashMap::new();
    m.insert("+", |a, b| a + b);
    m.insert("-", |a, b| b - a);
    m.insert("*", |a, b| a * b);
    m.insert("/", |a, b| a / b);
    m
}

fn eval(a: f64, op: &str, b: f64) -> Option<f64> {
    ops().get(op).map(|f| f(a, b))
}

fn main() {
    for (a, op, b) in [(6.0, "*", 7.0), (1.0, "/", 4.0), (2.0, "^", 3.0)] {
        match eval(a, op, b) {
            Some(r) => println!("{a} {op} {b} = {r}"),
            None => println!("unknown operator {op}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluates() {
        assert_eq!(eval(6.0, "*", 7.0), Some(42.0));
        assert_eq!(eval(1.0, "%", 2.0), None);
    }
}
