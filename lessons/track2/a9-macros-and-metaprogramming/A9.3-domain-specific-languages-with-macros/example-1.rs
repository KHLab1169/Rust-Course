#[derive(Debug)]
enum Response {
    Ok(String),
    NotFound,
}

macro_rules! router {
    ($( $method:ident $path:literal => $handler:expr ),* $(,)?) => {
        |method: &str, path: &str| -> Response {
            $(
                if method == stringify!($method) {
                    if let Some(params) = match_path($path, path) {
                        return $handler(params);
                    }
                }
            )*
            Response::NotFound
        }
    };
}

fn match_path(pattern: &str, path: &str) -> Option<Vec<String>> {
    let (p, a): (Vec<&str>, Vec<&str>) = (pattern.split('/').collect(), path.split('/').collect());
    if p.len() != a.len() {
        return None;
    }
    let mut params = Vec::new();
    for (pp, ap) in p.iter().zip(&a) {
        if pp.starts_with(':') {
            params.push(ap.to_string());
        } else if pp != ap {
            return None;
        }
    }
    Some(params)
}

fn main() {
    let app = router! {
        GET "/" => |_| Response::Ok("home".into()),
        GET "/books/:id" => |p: Vec<String>| Response::Ok(format!("book {}", p[0])),
        POST "/books" => |_| Response::Ok("created".into()),
        GET "/books/:id/reviews/:n" => |p: Vec<String>| Response::Ok(format!("review {} of book {}", p[1], p[0])),
    };
    for (m, path) in [("GET", "/"), ("GET", "/books/42"), ("POST", "/books"), ("GET", "/books/7/reviews/3"), ("DELETE", "/books/1")] {
        println!("{m:6} {path:22} -> {:?}", app(m, path));
    }
}