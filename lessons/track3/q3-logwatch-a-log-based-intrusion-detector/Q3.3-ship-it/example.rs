use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::thread;
use std::time::Duration;

/// Calls `on_line` for every new line appended to `path`, forever.
fn follow(path: &str, mut on_line: impl FnMut(&str)) -> std::io::Result<()> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::End(0))?;          // start at the end, like tail -f
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            thread::sleep(Duration::from_millis(250)); // nothing new yet
            continue;
        }
        on_line(line.trim_end());
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "/var/log/auth.log".into());
    follow(&path, |l| println!("new line: {l}"))
}