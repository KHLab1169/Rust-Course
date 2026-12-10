#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }

#[derive(Debug, Clone, PartialEq)]
pub struct CaseResult { pub id: String, pub verdict: Verdict, pub seconds: f64 }

pub fn parse_junit(xml: &str) -> Result<Vec<CaseResult>, roxmltree::Error> {
    let doc = roxmltree::Document::parse(xml)?;
    let cases = doc.descendants().filter(|n| n.has_tag_name("testcase")).map(|tc| {
        let has = |tag: &str| tc.children().any(|c| c.has_tag_name(tag));
        let verdict = if has("failure") || has("error") {
            Verdict::Failed
        } else if has("skipped") {
            Verdict::Skipped
        } else {
            Verdict::Passed
        };
        CaseResult {
            id: format!("{}::{}", tc.attribute("classname").unwrap_or("?"), tc.attribute("name").unwrap_or("?")),
            verdict,
            seconds: tc.attribute("time").and_then(|t| t.parse().ok()).unwrap_or(0.0),
        }
    });
    Ok(cases.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_verdicts() {
        let xml = r#"<testsuite><testcase classname="a" name="ok" time="0.5"/><testcase classname="a" name="bad"><failure/></testcase><testcase classname="a" name="skip"><skipped/></testcase></testsuite>"#;
        let r = parse_junit(xml).unwrap();
        assert_eq!(r.len(), 3);
        assert_eq!(r[0], CaseResult { id: "a::ok".into(), verdict: Verdict::Passed, seconds: 0.5 });
        assert_eq!(r[1].verdict, Verdict::Failed);
        assert_eq!(r[2].verdict, Verdict::Skipped);
        assert!(parse_junit("<not closed").is_err());
    }
}