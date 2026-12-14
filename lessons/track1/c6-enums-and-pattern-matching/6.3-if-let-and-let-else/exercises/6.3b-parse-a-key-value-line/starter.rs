fn parse_line(line: &str) -> Option<(String, i32)> {
    todo!()
}

fn main() {
    println!("{:?}", parse_line("timeout = 30"));
    println!("{:?}", parse_line("no equals sign"));
}
