enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    fn show(&self) -> String {
        todo!()
    }
}

fn main() {
    use Expr::*;
    let e = Mul(Box::new(Neg(Box::new(Add(Box::new(Num(2.0)), Box::new(Num(3.0)))))), Box::new(Num(4.0)));
    println!("{}", e.show());
}
