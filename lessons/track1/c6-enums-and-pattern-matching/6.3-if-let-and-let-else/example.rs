fn parse_port(s: &str) -> Option<u16> {
    let Ok(port) = s.parse::<u16>() else {
        return None;                  // let...else must leave the block
    };
    Some(port)
}

fn main() {
    let config_max: Option<u8> = Some(3);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    } else {
        println!("No maximum");
    }

    println!("{:?} {:?}", parse_port("8080"), parse_port("eighty"));
}