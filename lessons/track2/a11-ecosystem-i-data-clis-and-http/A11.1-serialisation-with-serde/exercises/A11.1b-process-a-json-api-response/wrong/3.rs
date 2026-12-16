/// In your project, add #[derive(Deserialize)] and #[serde(default)] on labels.
#[derive(Debug, Clone)]
pub struct Issue {
    pub id: u64,
    pub title: String,
    pub labels: Vec<String>,
    pub assignee: Option<String>,
}

pub fn unassigned_bugs(issues: &[Issue]) -> Vec<String> {
    issues
        .iter()
        .filter(|i| i.assignee.is_none() && i.labels.first().is_some_and(|l| l == "bug"))
        .map(|i| format!("#{} {}", i.id, i.title))
        .collect()
}

/* The rest of your project, with serde and serde_json. Issue there is:
 * #[derive(Debug, Deserialize)]
 * struct Issue { id: u64, title: String, #[serde(default)] labels: Vec<String>, assignee: Option<String> }

fn unassigned_bugs_in(json: &str) -> serde_json::Result<Vec<String>> {
    let issues: Vec<Issue> = serde_json::from_str(json)?;
    Ok(unassigned_bugs(&issues))
}

fn main() {
    let json = r#"[
      {"id": 1, "title": "Crash on login", "labels": ["bug"], "assignee": null, "url": "x"},
      {"id": 2, "title": "Dark mode", "labels": ["feature"]},
      {"id": 3, "title": "Typo", "labels": ["bug", "docs"], "assignee": "noor"}
    ]"#;
    match unassigned_bugs_in(json) {
        Ok(titles) => println!("{titles:?}"),
        Err(e) => eprintln!("not a list of issues: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_fields_are_ignored() {
        let json = r#"[{"id":5,"title":"x","labels":["bug"],"url":"y"},{"id":6,"title":"no labels"}]"#;
        assert_eq!(unassigned_bugs_in(json).unwrap(), vec!["#5 x"]);
    }
}
*/

fn main() {
    let issues = [
        Issue { id: 1, title: "Crash on login".into(), labels: vec!["bug".into()], assignee: None },
        Issue { id: 3, title: "Typo".into(), labels: vec!["bug".into()], assignee: Some("noor".into()) },
    ];
    println!("{:?}", unassigned_bugs(&issues));
}
