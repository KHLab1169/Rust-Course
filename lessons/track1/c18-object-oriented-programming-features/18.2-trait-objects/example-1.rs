trait Draw {
    fn draw(&self) -> String;
}

struct Button {
    label: String,
}

struct TextField {
    width: usize,
    placeholder: String,
}

struct Image {
    file: &'static str,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[ {} ]", self.label)
    }
}

impl Draw for TextField {
    fn draw(&self) -> String {
        format!("|{:<width$}|", self.placeholder, width = self.width)
    }
}

impl Draw for Image {
    fn draw(&self) -> String {
        format!("<img {}>", self.file)
    }
}

struct Screen {
    components: Vec<Box<dyn Draw>>,
}

impl Screen {
    fn render(&self) {
        for c in &self.components {
            println!("{}", c.draw());                  // dynamic dispatch
        }
    }
}

fn main() {
    let screen = Screen {
        components: vec![
            Box::new(Image { file: "logo.png" }),
            Box::new(TextField { width: 16, placeholder: "your email".into() }),
            Box::new(Button { label: "Subscribe".into() }),
        ],
    };
    screen.render();
    println!("a &dyn Draw is {} bytes (data pointer + vtable pointer), a &Button {}",
        std::mem::size_of::<&dyn Draw>(), std::mem::size_of::<&Button>());
}