#[derive(Debug, PartialEq)]
enum Command {
    Add(String),
    Remove(String),
    List,
    Rename(String, String),
}

fn parse(line: &str) -> Result<Command, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["add", item] => Ok(Command::Add(item.to_string())),
        ["remove", item] => Ok(Command::Remove(item.to_string())),
        ["list"] => Ok(Command::List),
        ["rename", old, new] => Ok(Command::Rename(old.to_string(), new.to_string())),
        [] => Err("empty command".into()),
        [cmd @ ("add" | "remove" | "rename" | "list"), ..] => Err(format!("wrong number of arguments for {cmd}")),
        [other, ..] => Err(format!("unknown command {other}")),
    }
}

fn main() {
    for l in ["add milk", "list", "rename milk oat-milk", "add", "fly away"] {
        println!("{l:?} -> {:?}", parse(l));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        assert_eq!(parse("add milk"), Ok(Command::Add("milk".into())));
        assert_eq!(parse("rename a b"), Ok(Command::Rename("a".into(), "b".into())));
        assert!(parse("add").unwrap_err().contains("wrong number"));
        assert!(parse("jump").unwrap_err().contains("unknown"));
    }
}