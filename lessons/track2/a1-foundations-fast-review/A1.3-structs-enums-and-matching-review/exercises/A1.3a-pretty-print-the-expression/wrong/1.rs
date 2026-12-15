enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    fn show(&self) -> String {
        match self {
            Expr::Num(n) => n.to_string(),
            Expr::Add(a, b) => format!("({} + {})", a.show(), b.show()),
            Expr::Mul(a, b) => format!("({} * {})", a.show(), b.show()),
            Expr::Neg(e) => format!("(-{})", e.show()),
        }
    }
}

fn main() {
    use Expr::*;
    let e = Mul(Box::new(Neg(Box::new(Add(Box::new(Num(2.0)), Box::new(Num(3.0)))))), Box::new(Num(4.0)));
    println!("{}", e.show());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shows() {
        let e = Expr::Add(Box::new(Expr::Num(1.0)), Box::new(Expr::Num(2.5)));
        assert_eq!(e.show(), "(1 + 2.5)");
    }
}
