use std::collections::BTreeMap;

macro_rules! my_vec {
    () => { Vec::new() };
    ( $( $x:expr ),+ $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}

macro_rules! map {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

macro_rules! getter {
    ($name:ident, $field:ident, $t:ty) => {
        fn $name(&self) -> $t {
            self.$field.clone()
        }
    };
}

struct Config {
    host: String,
    port: u16,
}

impl Config {
    getter!(host, host, String);
    getter!(port, port, u16);
}

fn main() {
    let empty: Vec<i32> = my_vec![];
    let v = my_vec![1, 2 + 3, 4 * 4,];
    println!("{empty:?} {v:?}");
    let prices = map! { "tea" => 450, "cake" => 650, "scone" => 300 };
    println!("{prices:?}");
    let c = Config { host: "localhost".into(), port: 8080 };
    println!("{}:{}", c.host(), c.port());
}