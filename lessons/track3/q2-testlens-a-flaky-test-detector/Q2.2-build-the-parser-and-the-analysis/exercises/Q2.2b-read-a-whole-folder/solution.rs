use std::path::{Path, PathBuf};

/// Parse every .xml file in a folder, one result per file, in file-name order. `parse` gets a file's
/// text; in your project it is parse_junit.
pub fn load_runs<T>(path: &Path, parse: impl Fn(&str) -> Result<T, String>) -> Result<Vec<T>, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(path)
        .map_err(|e| format!("reading folder {}: {e}", path.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "xml"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).map_err(|e| format!("reading {}: {e}", p.display()))?;
            parse(&text).map_err(|e| format!("parsing {}: {e}", p.display()))
        })
        .collect()
}

/* The rest of your project, with anyhow and roxmltree (load_dir and its test):

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }
#[derive(Debug, Clone)]
pub struct CaseResult { pub id: String, pub verdict: Verdict, pub seconds: f64 }

fn parse_junit(xml: &str) -> Result<Vec<CaseResult>> {
    let doc = roxmltree::Document::parse(xml)?;
    Ok(doc
        .descendants()
        .filter(|n| n.has_tag_name("testcase"))
        .map(|tc| {
            let has = |t: &str| tc.children().any(|c| c.has_tag_name(t));
            CaseResult {
                id: format!("{}::{}", tc.attribute("classname").unwrap_or("?"), tc.attribute("name").unwrap_or("?")),
                verdict: if has("failure") || has("error") { Verdict::Failed } else if has("skipped") { Verdict::Skipped } else { Verdict::Passed },
                seconds: tc.attribute("time").and_then(|t| t.parse().ok()).unwrap_or(0.0),
            }
        })
        .collect())
}

pub fn load_dir(path: &Path) -> Result<Vec<Vec<CaseResult>>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(path)
        .with_context(|| format!("reading folder {}", path.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "xml"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()))?;
            parse_junit(&text).with_context(|| format!("parsing {}", p.display()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loads_and_reports_bad_file() {
        let dir = std::env::temp_dir().join("testlens_load_dir_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.xml"), r#"<testsuite><testcase classname="x" name="y"/></testsuite>"#).unwrap();
        std::fs::write(dir.join("notes.txt"), "ignored").unwrap();
        assert_eq!(load_dir(&dir).unwrap().len(), 1);
        std::fs::write(dir.join("b.xml"), "<broken").unwrap();
        let err = format!("{:#}", load_dir(&dir).unwrap_err());
        assert!(err.contains("b.xml"), "{err}");
    }
}
*/
