pub trait Draw {
    fn draw(&self) -> String;
    fn width(&self) -> usize;
}

pub struct Button {
    pub label: String,
}

pub struct TextBox {
    pub text: String,
    pub size: usize,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[{}]", self.label)
    }

    fn width(&self) -> usize {
        self.label.chars().count() + 2
    }
}

impl Draw for TextBox {
    fn draw(&self) -> String {
        let cut: String = self.text.chars().take(self.size).collect();
        format!("{cut:<width$}|", width = self.size)
    }

    fn width(&self) -> usize {
        self.size + 1
    }
}

pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn render(&self) -> String {
        self.components.iter().map(|c| c.draw()).collect::<Vec<_>>().join("\n")
    }

    pub fn widest(&self) -> usize {
        self.components.iter().map(|c| c.width()).max().unwrap_or(0)
    }
}