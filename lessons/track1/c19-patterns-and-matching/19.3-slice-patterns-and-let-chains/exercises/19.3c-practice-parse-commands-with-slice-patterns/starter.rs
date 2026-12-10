#[derive(Debug, PartialEq)]
pub enum Command {
    Add { name: String, qty: u32 },
    Remove(String),
    List,
    Help,
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    todo!()
}
