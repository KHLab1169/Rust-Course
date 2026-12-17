//! Hidden tests for exercise Q2.2b, "Read a whole folder".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// A folder of its own for each case, removed when the case ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let path = std::env::temp_dir().join(format!("course_{}_q22b_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        for (file, text) in files {
            std::fs::write(path.join(file), text).unwrap();
        }
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// Stands in for parse_junit: the text of a "run" is its name, and "<broken" can't be parsed.
fn parse(text: &str) -> Result<String, String> {
    if text.starts_with("<run ") {
        Ok(text.trim_start_matches("<run ").trim_end_matches("/>").to_string())
    } else {
        Err("unexpected end of file".to_string())
    }
}

/// One run per file
#[test]
fn case_01() {
    let folder = Folder::new("one", &[("a.xml", "<run first/>"), ("b.xml", "<run second/>")]);
    let runs = load_runs(&folder.0, parse);
    assert_eq!(runs, Ok(vec!["first".to_string(), "second".to_string()]), "a folder with a.xml and b.xml");
}

/// In file-name order
#[test]
fn case_02() {
    // written in a mixed order, so neither the order of creation nor its reverse is the right one
    let names = ["run-07", "run-02", "run-11", "run-05", "run-09", "run-01", "run-12", "run-04", "run-08", "run-03", "run-10", "run-06"];
    let files: Vec<(String, String)> = names.iter().map(|n| (format!("{n}.xml"), format!("<run {n}/>"))).collect();
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(f, t)| (f.as_str(), t.as_str())).collect();
    let folder = Folder::new("order", &borrowed);
    let mut sorted: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    sorted.sort();
    assert_eq!(load_runs(&folder.0, parse), Ok(sorted), "12 files, run-01.xml to run-12.xml: the runs should come back in file-name order");
}

/// Other files are ignored
#[test]
fn case_03() {
    let folder = Folder::new("other", &[("a.xml", "<run first/>"), ("notes.txt", "not a report"), ("xml", "no extension"), ("b.xml", "<run second/>")]);
    let runs = load_runs(&folder.0, parse);
    assert_eq!(runs, Ok(vec!["first".to_string(), "second".to_string()]), "a.xml, b.xml, notes.txt and a file called xml: only the two .xml files are runs");
}

/// A broken file is named in the error
#[test]
fn case_04() {
    let folder = Folder::new("broken", &[("a.xml", "<run first/>"), ("b.xml", "<broken"), ("c.xml", "<run third/>")]);
    match load_runs(&folder.0, parse) {
        Ok(runs) => panic!("b.xml can't be parsed, so load_runs should return Err, not Ok({runs:?})"),
        Err(message) => {
            assert!(message.contains("b.xml"), "the error should name the file, b.xml. Your message: {message}");
        }
    }
}

/// The parser's message is kept
#[test]
fn case_05() {
    let folder = Folder::new("message", &[("b.xml", "<broken")]);
    let message = load_runs(&folder.0, parse).expect_err("b.xml can't be parsed, so load_runs should return Err");
    assert!(message.contains("unexpected end of file"), "the error should keep what the parser said (\"unexpected end of file\"). Your message: {message}");
}

/// A folder with no reports
#[test]
fn case_06() {
    let folder = Folder::new("empty", &[("notes.txt", "nothing here")]);
    assert_eq!(load_runs(&folder.0, parse), Ok(Vec::new()), "a folder with no .xml file");
}

/// A folder that doesn't exist
#[test]
fn case_07() {
    let folder = Folder::new("gone", &[]);
    let missing = folder.0.join("no-such-folder");
    assert!(load_runs(&missing, parse).is_err(), "a folder that doesn't exist should give Err");
}
