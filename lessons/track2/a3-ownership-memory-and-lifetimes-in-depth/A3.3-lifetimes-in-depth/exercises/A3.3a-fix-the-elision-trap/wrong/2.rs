struct Config<'a> {
    raw: &'a str,
}

impl<'a> Config<'a> {
    fn get(&self, key: &str) -> Option<&'a str> {
        self.raw.lines().find_map(|line| {
            let (k, v) = line.split_once('=')?;
            k.trim().starts_with(key).then(|| v.trim())
        })
    }
}

fn main() {
    let text = String::from("host = localhost\nport = 8080");
    let port;
    {
        let cfg = Config { raw: &text };
        port = cfg.get("port");
    }
    println!("{port:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outlives_config() {
        let text = String::from("a=1");
        let v = { Config { raw: &text }.get("a") };
        assert_eq!(v, Some("1"));
    }
}
