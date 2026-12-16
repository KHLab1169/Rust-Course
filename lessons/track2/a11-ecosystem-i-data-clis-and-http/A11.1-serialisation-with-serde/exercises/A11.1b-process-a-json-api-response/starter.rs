/// In your project, add #[derive(Deserialize)] and #[serde(default)] on labels.
#[derive(Debug, Clone)]
pub struct Issue {
    pub id: u64,
    pub title: String,
    pub labels: Vec<String>,
    pub assignee: Option<String>,
}

pub fn unassigned_bugs(issues: &[Issue]) -> Vec<String> {
    todo!()
}

fn main() {
    let issues = [
        Issue { id: 1, title: "Crash on login".into(), labels: vec!["bug".into()], assignee: None },
        Issue { id: 3, title: "Typo".into(), labels: vec!["bug".into()], assignee: Some("noor".into()) },
    ];
    println!("{:?}", unassigned_bugs(&issues));
}
