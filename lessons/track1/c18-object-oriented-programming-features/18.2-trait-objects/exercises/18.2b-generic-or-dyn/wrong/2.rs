trait Draw {
    fn draw(&self) -> String;
}
struct Button(&'static str);
struct Label(&'static str);
impl Draw for Button { fn draw(&self) -> String { format!("[{}]", self.0) } }
impl Draw for Label { fn draw(&self) -> String { self.0.to_string() } }

fn render_all<T: Draw>(items: &[T]) -> Vec<String> {
    items.iter().map(|i| i.draw()).collect()
}

fn render_dyn(items: &[&dyn Draw]) -> Vec<String> {
    items.iter().skip(1).map(|i| i.draw()).collect()
}

fn main() {
    println!("{:?}", render_all(&[Button("Save"), Button("Quit")]));
    println!("{:?}", render_dyn(&[&Label("Name:"), &Button("OK")]));
    // render_all(&[Label("x"), Button("y")]); // error: expected `Label`, found `Button`
}
