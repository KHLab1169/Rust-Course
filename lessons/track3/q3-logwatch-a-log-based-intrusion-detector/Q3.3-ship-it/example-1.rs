use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::thread;
use std::time::Duration;

struct Follower { path: std::path::PathBuf, reader: BufReader<File>, pos: u64 }

impl Follower {
    fn open_at_end(path: &std::path::Path) -> std::io::Result<Self> {
        let mut f = File::open(path)?;
        let pos = f.seek(SeekFrom::End(0))?;
        Ok(Follower { path: path.into(), reader: BufReader::new(f), pos })
    }

    /// Returns any complete new lines; reopens from the start if the file was truncated.
    fn poll(&mut self) -> std::io::Result<Vec<String>> {
        let len = std::fs::metadata(&self.path)?.len();
        if len < self.pos {
            println!("  (file truncated: reopening from the start)");
            let f = File::open(&self.path)?;
            self.reader = BufReader::new(f);
            self.pos = 0;
        }
        let mut lines = Vec::new();
        let mut line = String::new();
        while self.reader.read_line(&mut line)? > 0 {
            if !line.ends_with('\n') {                       // a partial line: wait for the rest
                self.reader.seek(SeekFrom::Start(self.pos))?;
                break;
            }
            self.pos += line.len() as u64;
            lines.push(line.trim_end().to_string());
            line.clear();
        }
        Ok(lines)
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("logwatch-demo-{}.log", std::process::id()));
    std::fs::write(&path, "old line, before we started\n")?;
    let mut follower = Follower::open_at_end(&path)?;

    let writer_path = path.clone();
    let writer = thread::spawn(move || -> std::io::Result<()> {
        let mut f = OpenOptions::new().append(true).open(&writer_path)?;
        writeln!(f, "Failed password for root from 203.0.113.9")?;
        write!(f, "Failed password for adm")?;                // half a line...
        f.flush()?;
        thread::sleep(Duration::from_millis(60));
        writeln!(f, "in from 203.0.113.9")?;                // ...completed later
        thread::sleep(Duration::from_millis(60));
        std::fs::write(&writer_path, "")?;                  // logrotate-style truncation
        let mut f = OpenOptions::new().append(true).open(&writer_path)?;
        writeln!(f, "Accepted publickey for noor from 198.51.100.7")?;
        Ok(())
    });

    for _ in 0..12 {
        for line in follower.poll()? {
            println!("new line: {line}");
        }
        thread::sleep(Duration::from_millis(25));
    }
    writer.join().unwrap()?;
    std::fs::remove_file(&path)?;
    Ok(())
}