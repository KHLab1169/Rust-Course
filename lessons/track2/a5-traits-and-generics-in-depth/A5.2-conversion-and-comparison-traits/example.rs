use std::cmp::Ordering;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Version { major: u32, minor: u32, patch: u32 }

impl FromStr for Version {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.trim_start_matches('v').split('.').collect();
        let [a, b, c] = parts.as_slice() else { return Err(format!("expected X.Y.Z, got {s}")) };
        let n = |x: &str| x.parse::<u32>().map_err(|e| format!("{x}: {e}"));
        Ok(Version { major: n(a)?, minor: n(b)?, patch: n(c)? })
    }
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(o.major, o.minor, o.patch))
    }
}
impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}

impl From<(u32, u32, u32)> for Version {
    fn from((major, minor, patch): (u32, u32, u32)) -> Self { Version { major, minor, patch } }
}

fn main() {
    let mut vs: Vec<Version> = ["1.10.0", "v1.2.3", "0.9.12"].iter().map(|s| s.parse().unwrap()).collect();
    vs.sort();
    println!("{vs:?}");
    let v: Version = (2, 0, 0).into();
    println!("{} {:?}", v > vs[2], "1.x".parse::<Version>());
    println!("{:?}", Version::default());
}