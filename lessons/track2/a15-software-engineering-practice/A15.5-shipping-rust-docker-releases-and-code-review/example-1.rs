fn bump(version: (u32, u32, u32), commits: &[&str]) -> (u32, u32, u32) {
    let (major, minor, patch) = version;
    let breaking = commits.iter().any(|c| {
        c.split(':').next().is_some_and(|t| t.ends_with('!')) || c.contains("BREAKING CHANGE")
    });
    let feature = commits.iter().any(|c| c.starts_with("feat"));
    let fix = commits.iter().any(|c| c.starts_with("fix") || c.starts_with("perf"));
    if breaking && major > 0 {
        (major + 1, 0, 0)
    } else if breaking || feature {
        (major, minor + 1, 0) // before 1.0, breaking changes bump the minor version
    } else if fix {
        (major, minor, patch + 1)
    } else {
        version
    }
}

fn main() {
    let releases: [(&str, &[&str]); 4] = [
        ("docs only", &["docs: explain setup", "chore: bump deps"]),
        ("a fix", &["fix(parser): reject empty names", "test: cover empty names"]),
        ("a feature", &["feat(api): add shift swap", "fix: typo in error"]),
        ("breaking", &["feat(api)!: remove v1 endpoints"]),
    ];
    for (label, commits) in releases {
        let (a, b, c) = bump((1, 4, 2), commits);
        let (x, y, z) = bump((0, 9, 3), commits);
        println!("{label:<10} 1.4.2 -> {a}.{b}.{c}   0.9.3 -> {x}.{y}.{z}");
    }
}