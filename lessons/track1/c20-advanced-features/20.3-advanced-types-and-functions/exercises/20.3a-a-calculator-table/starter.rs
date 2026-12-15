use std::collections::HashMap;

fn ops() -> HashMap<&'static str, fn(f64, f64) -> f64> {
    todo!()
}

fn eval(a: f64, op: &str, b: f64) -> Option<f64> {
    todo!()
}

fn main() {
    for (a, op, b) in [(6.0, "*", 7.0), (1.0, "/", 4.0), (2.0, "^", 3.0)] {
        match eval(a, op, b) {
            Some(r) => println!("{a} {op} {b} = {r}"),
            None => println!("unknown operator {op}"),
        }
    }
}
