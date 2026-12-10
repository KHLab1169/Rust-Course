#[derive(Debug, PartialEq)]
pub enum Command {
    Add { name: String, qty: u32 },
    Remove(String),
    List,
    Help,
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words[..] {
        ["add", name] => Ok(Command::Add { name: name.to_string(), qty: 1 }),
        ["add", name, qty] => match qty.parse::<u32>() {
            Ok(q) if q > 0 => Ok(Command::Add { name: name.to_string(), qty: q }),
            _ => Err(format!("bad quantity: {qty}")),
        },
        ["remove", name] => Ok(Command::Remove(name.to_string())),
        ["list"] => Ok(Command::List),
        [] | ["help"] => Ok(Command::Help),
        _ => Err(format!("unknown command: {}", line.trim())),
    }
}