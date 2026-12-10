use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

pub struct Kv { file: File, map: HashMap<String, String> }

impl Kv {
    pub fn open(path: &Path) -> io::Result<Kv> {
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(path)?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        let mut map = HashMap::new();
        for line in text.lines() {                       // a text log keeps the test readable
            match line.split_once('\t') {
                Some(("-", k)) => { map.remove(k); }
                Some((k, v)) => { map.insert(k.to_string(), v.to_string()); }
                None => {}
            }
        }
        Ok(Kv { file, map })
    }
    pub fn set(&mut self, k: &str, v: &str) -> io::Result<()> {
        writeln!(self.file, "{k}\t{v}")?;
        self.map.insert(k.into(), v.into());
        Ok(())
    }
    pub fn remove(&mut self, k: &str) -> io::Result<bool> {
        writeln!(self.file, "-\t{k}")?;
        Ok(self.map.remove(k).is_some())
    }
    pub fn get(&self, k: &str) -> Option<&str> { self.map.get(k).map(|s| s.as_str()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("kv-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn values_survive_reopen() -> io::Result<()> {
        let p = temp("reopen");
        { let mut kv = Kv::open(&p)?; kv.set("a", "1")?; kv.set("b", "2")?; kv.set("a", "3")?; }
        let kv = Kv::open(&p)?;
        assert_eq!((kv.get("a"), kv.get("b")), (Some("3"), Some("2")));
        Ok(())
    }

    #[test]
    fn removals_survive_reopen() -> io::Result<()> {
        let p = temp("remove");
        { let mut kv = Kv::open(&p)?; kv.set("a", "1")?; assert!(kv.remove("a")?); assert!(!kv.remove("zz")?); }
        assert_eq!(Kv::open(&p)?.get("a"), None);
        Ok(())
    }

    #[test]
    fn set_after_remove_wins() -> io::Result<()> {
        let p = temp("resurrect");
        { let mut kv = Kv::open(&p)?; kv.set("a", "1")?; kv.remove("a")?; kv.set("a", "2")?; }
        assert_eq!(Kv::open(&p)?.get("a"), Some("2"));
        Ok(())
    }
}