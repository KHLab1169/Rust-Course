use std::marker::PhantomData;

struct Open;
struct Closed;

struct Connection<State> {
    addr: String,
    _state: PhantomData<State>,     // zero bytes, compile-time only
}

impl Connection<Closed> {
    fn new(addr: &str) -> Self { Connection { addr: addr.into(), _state: PhantomData } }
    fn open(self) -> Connection<Open> { Connection { addr: self.addr, _state: PhantomData } }
}

impl Connection<Open> {
    fn send(&self, msg: &str) -> String { format!("sent {msg:?} to {}", self.addr) }
    fn close(self) -> Connection<Closed> { Connection { addr: self.addr, _state: PhantomData } }
}

#[derive(Debug)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> {
        let mut out = [[0; R]; C];
        for r in 0..R { for c in 0..C { out[c][r] = self.0[r][c]; } }
        Matrix(out)
    }
}

fn main() {
    let conn = Connection::new("db:5432").open();
    println!("{}", conn.send("SELECT 1"));
    let _closed = conn.close();
    // _closed.send("x"); // error: no method `send` for Connection<Closed>
    let m = Matrix([[1, 2, 3], [4, 5, 6]]);
    println!("{:?}", m.transpose());
    println!("size of Connection<Open>: {}", std::mem::size_of::<Connection<Open>>());
}