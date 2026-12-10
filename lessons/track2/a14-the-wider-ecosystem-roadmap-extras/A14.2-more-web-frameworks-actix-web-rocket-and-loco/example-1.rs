use std::collections::HashMap;

/// What every framework does for you: turn a raw request into typed arguments.
struct Request<'a> {
    path: &'a str,
    query: &'a str,
}

fn path_param<'a>(req: &Request<'a>, pattern: &str) -> Option<&'a str> {
    let prefix = pattern.split('{').next()?;
    req.path.strip_prefix(prefix)
}

fn query_params<'a>(req: &Request<'a>) -> HashMap<&'a str, &'a str> {
    req.query.split('&').filter_map(|kv| kv.split_once('=')).collect()
}

fn get_task(id: u32, verbose: bool) -> String {
    if verbose { format!("task {id} (full details)") } else { format!("task {id}") }
}

fn main() {
    let req = Request { path: "/tasks/42", query: "verbose=true&page=1" };
    let id: u32 = path_param(&req, "/tasks/{id}").and_then(|s| s.parse().ok()).unwrap_or(0);
    let verbose = query_params(&req).get("verbose") == Some(&"true");
    println!("{}", get_task(id, verbose));
}