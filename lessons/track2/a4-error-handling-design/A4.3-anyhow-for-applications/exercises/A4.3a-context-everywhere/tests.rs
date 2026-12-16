//! Hidden tests for exercise A4.3a, "Context everywhere".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

use std::path::PathBuf;

// A folder of its own for one test, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("rust-course-a43a-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).expect("the test couldn't make a temporary folder");
        Folder(path)
    }
    fn path(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }
    fn write(&self, name: &str, text: &str) -> String {
        fs::write(self.0.join(name), text).expect("the test couldn't write a temporary file");
        self.path(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Adds the sizes
#[test]
fn case_01() {
    let folder = Folder::new("sizes");
    let (a, b) = (folder.write("a.txt", "hello"), folder.write("b.txt", "1234567"));
    let manifest = folder.write("manifest.txt", &format!("{a}\n{b}\n"));
    match total_size(&manifest) {
        Ok(total) => assert_eq!(total, 12, "the total for files of 5 and 7 bytes"),
        Err(e) => panic!("total_size should be Ok for two files that exist, got: {e:#}"),
    }
}

/// Blank lines and spaces
#[test]
fn case_02() {
    let folder = Folder::new("blank");
    let a = folder.write("a.txt", "hello");
    let manifest = folder.write("manifest.txt", &format!("\n  {a}  \n\n   \n"));
    match total_size(&manifest) {
        Ok(total) => assert_eq!(total, 5, "one file of 5 bytes among blank lines"),
        Err(e) => panic!("blank lines and spaces around a path should be ignored, got: {e:#}"),
    }
    let empty = folder.write("empty.txt", "");
    assert_eq!(total_size(&empty).ok(), Some(0), "an empty manifest");
}

/// Names the missing file
#[test]
fn case_03() {
    let folder = Folder::new("missing");
    let (a, gone) = (folder.write("a.txt", "hello"), folder.path("gone.bin"));
    let manifest = folder.write("manifest.txt", &format!("{a}\n{gone}\n"));
    match total_size(&manifest) {
        Ok(total) => panic!("gone.bin doesn't exist, so total_size should be an error, got Ok({total})"),
        Err(e) => assert!(format!("{e:#}").contains("gone.bin"), "the error should name gone.bin, the file that is missing, but it says: {e:#}"),
    }
}

/// Names a missing manifest
#[test]
fn case_04() {
    let folder = Folder::new("no-manifest");
    match total_size(&folder.path("list-of-files.txt")) {
        Ok(total) => panic!("the manifest doesn't exist, so total_size should be an error, got Ok({total})"),
        Err(e) => assert!(format!("{e:#}").contains("list-of-files.txt"), "the error should name the manifest, list-of-files.txt, but it says: {e:#}"),
    }
}
