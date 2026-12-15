trait Draw {
    fn draw(&self) -> String;
}
struct Button(&'static str);
struct Label(&'static str);
impl Draw for Button { fn draw(&self) -> String { format!("[{}]", self.0) } }
impl Draw for Label { fn draw(&self) -> String { self.0.to_string() } }

fn render_all<T: Draw>(items: &[T]) -> Vec<String> {
    todo!()
}

fn render_dyn(items: &[&dyn Draw]) -> Vec<String> {
    todo!()
}

fn main() {
    println!("{:?}", render_all(&[Button("Save"), Button("Quit")]));
    println!("{:?}", render_dyn(&[&Label("Name:"), &Button("OK")]));
}
