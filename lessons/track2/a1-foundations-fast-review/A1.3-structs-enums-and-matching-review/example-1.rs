use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

use Expr::*;

#[derive(Debug, PartialEq)]
enum EvalError {
    UnknownVariable(String),
    DivisionByZero,
}

impl Expr {
    fn eval(&self, env: &HashMap<&str, f64>) -> Result<f64, EvalError> {
        Ok(match self {
            Num(n) => *n,
            Var(name) => *env.get(name.as_str()).ok_or_else(|| EvalError::UnknownVariable(name.clone()))?,
            Add(a, b) => a.eval(env)? + b.eval(env)?,
            Mul(a, b) => a.eval(env)? * b.eval(env)?,
            Div(a, b) => {
                let d = b.eval(env)?;
                if d == 0.0 {
                    return Err(EvalError::DivisionByZero);
                }
                a.eval(env)? / d
            }
        })
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Num(n) => write!(f, "{n}"),
            Var(v) => write!(f, "{v}"),
            Add(a, b) => write!(f, "({a} + {b})"),
            Mul(a, b) => write!(f, "{a} * {b}"),
            Div(a, b) => write!(f, "{a} / {b}"),
        }
    }
}

fn main() {
    let price_with_tax = Mul(Box::new(Add(Box::new(Var("price".into())), Box::new(Num(2.0)))), Box::new(Num(1.15)));
    let env = HashMap::from([("price", 18.0), ("people", 0.0)]);
    println!("{price_with_tax} = {:?}", price_with_tax.eval(&env));
    let split = Div(Box::new(price_with_tax.clone()), Box::new(Var("people".into())));
    println!("{split} = {:?}", split.eval(&env));
    println!("{} = {:?}", Var("tip".into()), Var("tip".into()).eval(&env));
}