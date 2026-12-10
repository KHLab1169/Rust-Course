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
        todo!()
    }

    fn width(&self) -> usize {
        todo!()
    }
}

impl Draw for TextBox {
    fn draw(&self) -> String {
        todo!()
    }

    fn width(&self) -> usize {
        todo!()
    }
}

pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn render(&self) -> String {
        todo!()
    }

    pub fn widest(&self) -> usize {
        todo!()
    }
}
