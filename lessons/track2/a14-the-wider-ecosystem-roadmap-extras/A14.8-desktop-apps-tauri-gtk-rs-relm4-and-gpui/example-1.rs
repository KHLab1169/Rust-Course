/// The core of relm4 and iced: state + message -> new state. No window needed to test it.
#[derive(Debug, Default, PartialEq)]
struct Model {
    query: String,
    results: Vec<String>,
    error: Option<String>,
}

enum Msg {
    QueryChanged(String),
    Search,
}

fn update(m: &mut Model, msg: Msg, data: &[&str]) {
    match msg {
        Msg::QueryChanged(q) => m.query = q,
        Msg::Search if m.query.trim().is_empty() => m.error = Some(String::from("type something to search")),
        Msg::Search => {
            m.error = None;
            m.results = data.iter().filter(|d| d.contains(m.query.as_str())).map(|d| d.to_string()).collect();
        }
    }
}

fn main() {
    let data = ["tea", "teapot", "jam"];
    let mut m = Model::default();
    update(&mut m, Msg::Search, &data);
    println!("{:?}", m.error);
    update(&mut m, Msg::QueryChanged("tea".into()), &data);
    update(&mut m, Msg::Search, &data);
    println!("{:?} {:?}", m.results, m.error);
}