#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }

pub fn verdicts(xml: &str) -> Result<Vec<(String, Verdict)>, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    Ok(doc.descendants().filter(|n| n.has_tag_name("testcase")).map(|tc| {
        let has = |t: &str| tc.children().any(|c| c.has_tag_name(t));
        let v = if has("failure") || has("error") { Verdict::Failed } else if has("skipped") { Verdict::Skipped } else { Verdict::Passed };
        (tc.attribute("name").unwrap_or("?").to_string(), v)
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_counts_as_failure() {
        let x = r#"<testsuite><testcase name="a"><error type="NPE"/></testcase></testsuite>"#;
        assert_eq!(verdicts(x).unwrap(), vec![("a".to_string(), Verdict::Failed)]);
    }

    #[test]
    fn nested_suites_and_output_noise() {
        let x = r#"<testsuites><testsuite><testsuite><testcase name="deep"><system-out>log</system-out></testcase></testsuite></testsuite></testsuites>"#;
        assert_eq!(verdicts(x).unwrap(), vec![("deep".to_string(), Verdict::Passed)]);
    }

    #[test]
    fn skipped_and_passed() {
        let x = r#"<testsuite><testcase name="s"><skipped message="wip"/></testcase><testcase name="p"/></testsuite>"#;
        let v: Vec<Verdict> = verdicts(x).unwrap().into_iter().map(|(_, v)| v).collect();
        assert_eq!(v, vec![Verdict::Skipped, Verdict::Passed]);
    }

    #[test]
    fn malformed_xml_is_a_descriptive_error() {
        let err = verdicts("<testsuite><testcase name=\"x\">").unwrap_err();
        assert!(err.contains("never closed"), "unexpected message: {err}");
    }
}