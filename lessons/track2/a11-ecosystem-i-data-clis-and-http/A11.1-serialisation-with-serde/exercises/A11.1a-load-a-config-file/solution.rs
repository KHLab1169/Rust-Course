use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Server { host: String, port: u16 }

fn default_level() -> String { "info".into() }

#[derive(Debug, Deserialize, PartialEq)]
struct Config {
    server: Server,
    #[serde(default)]
    upstreams: Vec<String>,
    #[serde(default = "default_level")]
    log_level: String,
}

fn load(text: &str) -> Result<Config, toml::de::Error> {
    toml::from_str(text)
}

fn main() {
    let c = load("upstreams = [\"http://a\"]\n[server]\nhost = \"0.0.0.0\"\nport = 8080\n").unwrap();
    println!("{c:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_file_sets_every_field() {
        let text = "log_level = \"debug\"\nupstreams = [\"http://a\", \"http://b\"]\n[server]\nhost = \"0.0.0.0\"\nport = 8080\n";
        let expected = Config {
            server: Server { host: "0.0.0.0".into(), port: 8080 },
            upstreams: vec!["http://a".into(), "http://b".into()],
            log_level: "debug".into(),
        };
        assert_eq!(load(text).unwrap(), expected);
    }
    #[test]
    fn minimal_uses_defaults() {
        let c = load("[server]\nhost = \"h\"\nport = 1\n").unwrap();
        assert_eq!(c.log_level, "info");
        assert!(c.upstreams.is_empty());
    }
    #[test]
    fn bad_port_is_error() {
        assert!(load("[server]\nhost = \"h\"\nport = 99999\n").is_err());
    }
}