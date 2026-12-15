fn describe(code: u16) -> String {
    todo!()
}

fn main() {
    for c in [200, 204, 302, 307, 404, 418, 503, 999] {
        println!("{c}: {}", describe(c));
    }
}
