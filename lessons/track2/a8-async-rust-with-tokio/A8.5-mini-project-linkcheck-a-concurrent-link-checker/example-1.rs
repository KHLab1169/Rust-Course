use std::collections::BTreeMap;

/// Pull every href="..." target out of an HTML page, keeping absolute http(s) links only.
fn links(html: &str) -> Vec<&str> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"))
        .collect()
}

/// Group links by host, so a checker can rate-limit each server separately.
fn by_host<'a>(urls: &[&'a str]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for url in urls {
        let host = url.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("");
        groups.entry(host).or_default().push(url);
    }
    groups
}

fn main() {
    let page = r#"<a href="https://docs.rs/tokio">tokio</a> <a href="/about">about</a>
<a href="https://docs.rs/reqwest">reqwest</a> <a href="http://example.com/x">x</a>"#;
    let found = links(page);
    println!("{} absolute links", found.len());
    for (host, urls) in by_host(&found) {
        println!("{host}: {}", urls.len());
    }
}