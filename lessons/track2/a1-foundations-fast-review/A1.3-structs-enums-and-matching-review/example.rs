enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    fn eval(&self) -> f64 {
        match self {
            Expr::Num(n) => *n,
            Expr::Add(a, b) => a.eval() + b.eval(),
            Expr::Mul(a, b) => a.eval() * b.eval(),
            Expr::Neg(e) => -e.eval(),
        }
    }
}

fn main() {
    use Expr::*;
    // -(2 + 3) * 4
    let e = Mul(Box::new(Neg(Box::new(Add(Box::new(Num(2.0)), Box::new(Num(3.0)))))), Box::new(Num(4.0)));
    println!("{}", e.eval());
}