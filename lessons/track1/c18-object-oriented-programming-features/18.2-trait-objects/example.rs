pub trait Draw {
    fn draw(&self) -> String;
}

pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn run(&self) {
        for c in self.components.iter() {
            println!("{}", c.draw());
        }
    }
}

pub struct Button { pub label: String }
impl Draw for Button {
    fn draw(&self) -> String { format!("[ {} ]", self.label) }
}

struct SelectBox { options: Vec<String> }
impl Draw for SelectBox {
    fn draw(&self) -> String { format!("<{}>", self.options.join(" | ")) }
}

fn main() {
    let screen = Screen {
        components: vec![
            Box::new(SelectBox { options: vec!["Yes".into(), "Maybe".into(), "No".into()] }),
            Box::new(Button { label: "OK".into() }),
        ],
    };
    screen.run();
}