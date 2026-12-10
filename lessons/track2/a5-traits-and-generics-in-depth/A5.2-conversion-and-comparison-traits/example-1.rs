use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for Version {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.trim_start_matches('v').split('.').collect();
        let [a, b, c] = parts.as_slice() else {
            return Err(format!("{s:?}: expected MAJOR.MINOR.PATCH"));
        };
        let num = |p: &str| p.parse::<u32>().map_err(|e| format!("{s:?}: {e}"));
        Ok(Version { major: num(a)?, minor: num(b)?, patch: num(c)? })
    }
}

impl From<(u32, u32, u32)> for Version {
    fn from((major, minor, patch): (u32, u32, u32)) -> Self {
        Version { major, minor, patch }
    }
}

impl TryFrom<&[u32]> for Version {
    type Error = String;
    fn try_from(parts: &[u32]) -> Result<Self, Self::Error> {
        match parts {
            [a, b, c] => Ok((*a, *b, *c).into()),
            _ => Err(format!("need 3 numbers, got {}", parts.len())),
        }
    }
}

fn describe(label: impl AsRef<str>, v: impl Into<Version>) -> String {
    format!("{}: {}", label.as_ref(), v.into())
}

fn main() {
    let mut versions: Vec<Version> = ["1.10.0", "v1.2.3", "1.2.10", "0.9.9"].iter().map(|s| s.parse().unwrap()).collect();
    versions.sort();
    println!("{}", versions.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" < "));
    println!("{:?}", "1.2".parse::<Version>());
    println!("{:?} {:?}", Version::try_from(&[2, 0, 1][..]), Version::try_from(&[2, 0][..]));
    println!("{} | {}", describe("from a tuple", (3, 1, 4)), describe(String::from("owned label"), Version::default()));
    println!("max: {}", versions.iter().max().unwrap());
}