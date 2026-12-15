#[derive(Debug, PartialEq)]
enum Command {
    Add(String),
    Remove(String),
    List,
    Rename(String, String),
}

fn parse(line: &str) -> Result<Command, String> {
    todo!()
}

fn main() {
    for l in ["add milk", "list", "rename milk oat-milk", "add", "fly away"] {
        println!("{l:?} -> {:?}", parse(l));
    }
}
