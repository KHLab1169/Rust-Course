type Handler = fn(&str) -> String;

macro_rules! routes {
    ($($method:ident $path:literal => $handler:expr),* $(,)?) => {{
        let mut table: Vec<(&'static str, &'static str, Handler)> = Vec::new();
        $( table.push((stringify!($method), $path, $handler)); )*
        table
    }};
}

fn dispatch(table: &[(&str, &str, Handler)], method: &str, path: &str, body: &str) -> String {
    table.iter()
        .find(|(m, p, _)| *m == method && *p == path)
        .map(|(_, _, h)| h(body))
        .unwrap_or_else(|| String::from("404 not found"))
}

fn main() {
    let table = routes! {
        GET "/health" => |_| String::from("ok"),
        POST "/echo" => |b| format!("you said {b}"),
    };
    println!("{}", dispatch(&table, "GET", "/health", ""));
    println!("{}", dispatch(&table, "POST", "/echo", "hi"));
    println!("{}", dispatch(&table, "GET", "/nope", ""));
}