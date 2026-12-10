#[derive(Debug, PartialEq)]
struct Config {
    name: String,
    times: u32,
}

fn parse_args(args: &[&str]) -> Result<Config, String> {
    let Some(name) = args.first() else {
        return Err(String::from("usage: greet NAME [TIMES]"));
    };
    let times = match args.get(1) {
        None => 0,
        Some(t) => match t.parse::<u32>() {
            Ok(n) if n > 0 => n,
            _ => return Err(String::from("TIMES must be a positive number")),
        },
    };
    Ok(Config { name: name.to_string(), times })
}
