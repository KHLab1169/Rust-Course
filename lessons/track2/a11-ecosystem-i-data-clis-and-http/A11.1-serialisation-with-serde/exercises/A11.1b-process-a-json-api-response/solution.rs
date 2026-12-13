use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Issue {
    id: u64,
    title: String,
    #[serde(default)]
    labels: Vec<String>,
    assignee: Option<String>,
}

fn unassigned_bugs(json: &str) -> serde_json::Result<Vec<String>> {
    let issues: Vec<Issue> = serde_json::from_str(json)?;
    Ok(issues
        .into_iter()
        .filter(|i| i.assignee.is_none() && i.labels.iter().any(|l| l == "bug"))
        .map(|i| format!("#{} {}", i.id, i.title))
        .collect())
}

fn main() {
    let json = r#"[
      {"id": 1, "title": "Crash on login", "labels": ["bug"], "assignee": null, "url": "x"},
      {"id": 2, "title": "Dark mode", "labels": ["feature"]},
      {"id": 3, "title": "Typo", "labels": ["bug", "docs"], "assignee": "noor"}
    ]"#;
    println!("{:?}", unassigned_bugs(json).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters() {
        let j = r#"[{"id":5,"title":"x","labels":["bug"]}]"#;
        assert_eq!(unassigned_bugs(j).unwrap(), vec!["#5 x"]);
    }
}